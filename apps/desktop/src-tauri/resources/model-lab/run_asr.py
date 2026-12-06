"""Local ASR runner shared by Engine Lab and the repeatable corpus benchmark."""

import argparse
import base64
from contextlib import contextmanager, redirect_stdout
import json
import os
from pathlib import Path
import re
import secrets
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import wave

MODELS = ("whisper", "qwen3-asr-1.7b", "nemotron-iq4-nl", "nemotron-nvfp4")
NEMOTRON_PREFIX = "NVIDIA-Nemotron-3.5-Transcribe-30B-A4B"
NEMO_RUNTIME = "nemo-speech-0.3.1-windows-x86_64-cuda"
NO_WINDOW = subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0


def nemo_executable(root):
    return root / NEMO_RUNTIME / "bin" / "nemo-speech.exe"


def listen_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


@contextmanager
def nemo_runner(root, model, language, draft_model):
    variant = {"nemotron-iq4-nl": "IQ4_NL", "nemotron-nvfp4": "NVFP4"}[model]
    model_dir = root / "nemotron"
    decoder = model_dir / f"{NEMOTRON_PREFIX}-{variant}.gguf"
    encoder = model_dir / f"{NEMOTRON_PREFIX}-Encoder-F16.gguf"
    runtime = nemo_executable(root)
    missing = [str(file) for file in (runtime, decoder, encoder) if not file.is_file()]
    if missing:
        raise RuntimeError(f"Missing NeMo files: {', '.join(missing)}")

    port = listen_port()
    origin = f"http://127.0.0.1:{port}"
    token = secrets.token_urlsafe(32)
    client = urllib.request.build_opener(urllib.request.ProxyHandler({}))

    def transcribe(wav, options=None):
        if options is not None:
            return rich_transcription(client, origin, token, decoder.name, wav, options)
        boundary = secrets.token_hex(16)
        head = (
            f'--{boundary}\r\nContent-Disposition: form-data; name="language"\r\n\r\n{language}\r\n'
            f'--{boundary}\r\nContent-Disposition: form-data; name="file"; filename="audio.wav"\r\n'
            'Content-Type: audio/wav\r\n\r\n'
        ).encode()
        payload = head + wav.read_bytes() + f"\r\n--{boundary}--\r\n".encode()
        request = urllib.request.Request(
            f"{origin}/v1/audio/transcriptions",
            data=payload,
            headers={
                "Authorization": f"Bearer {token}",
                "Content-Type": f"multipart/form-data; boundary={boundary}",
            },
        )
        try:
            with client.open(request, timeout=180) as response:
                return json.load(response)["text"].strip()
        except urllib.error.HTTPError as exc:
            raise RuntimeError(f"NeMo HTTP {exc.code}: {exc.read(1024).decode(errors='replace')}") from exc

    env = {**os.environ, "NEMO_SPEECH_HTTP_API_KEY": token}
    args = [
        str(runtime), "serve", "--host", "127.0.0.1", "--port", str(port),
        "--device", "cuda:0", "--asr-model", str(decoder),
        "--asr.salm.encoder_path", str(encoder),
        "--asr.salm.max_sequences", "1", "--asr.salm.max_context", "4096",
        "--asr.salm.n_batch", "512", "--asr.salm.encoder_max_batch", "4",
    ]
    if draft_model is not None:
        args += ["--asr.salm.dflash_path", str(draft_model.resolve(strict=True))]
    with tempfile.TemporaryFile() as log, subprocess.Popen(
        args, stdin=subprocess.DEVNULL, stdout=log, stderr=log,
        cwd=runtime.parent, env=env, creationflags=NO_WINDOW,
    ) as proc:
        try:
            deadline = time.monotonic() + 180
            while proc.poll() is None and time.monotonic() < deadline:
                try:
                    with client.open(f"{origin}/ready", timeout=1):
                        break
                except (OSError, urllib.error.URLError):
                    time.sleep(0.25)
            else:
                if proc.poll() is None:
                    proc.kill()
                    proc.wait()
                log.seek(max(0, log.seek(0, 2) - 2400))
                raise RuntimeError(f"NeMo failed to start: {log.read().decode(errors='replace')}")
            yield transcribe
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()


def rich_transcription(client, origin, token, model, audio, options):
    # The runtime limits the JSON body to 256 MiB. Allow for base64 and metadata.
    with audio.open("rb") as source:
        data = source.read(180 * 1024 * 1024 + 1)
    if len(data) > 180 * 1024 * 1024:
        raise ValueError("Choose an audio file under 180 MiB or export it as compressed FLAC.")
    content = []
    if options.get("instruction"):
        content.append({"type": "text", "text": options["instruction"]})
    content.append({"type": "input_audio", "input_audio": {
        "format": audio.suffix.lower().lstrip("."),
        "data": base64.b64encode(data).decode("ascii"),
    }})
    body = {"model": model, "temperature": 0, "messages": [{"role": "user", "content": content}]}
    if options.get("language"):
        body["language"] = options["language"]
    if options.get("timestamps"):
        body.update(word_timestamps=True, subtitle_format="vtt")
    request = urllib.request.Request(
        f"{origin}/v1/chat/completions", json.dumps(body).encode(),
        headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"},
    )
    try:
        with client.open(request, timeout=180) as response:
            reply = json.load(response)
    except urllib.error.HTTPError as exc:
        detail = json.loads(exc.read(4096)).get("error", {}).get("message", exc.reason)
        raise RuntimeError(f"NeMo HTTP {exc.code}: {detail}") from exc
    transcription = reply.get("transcription") or {}
    vtt = (transcription.get("subtitles") or {}).get("text")
    if vtt and not options.get("speakers"):
        vtt = re.sub(r"</?v(?: [^>\r\n]+)?>", "", vtt)
    return {
        "text": (reply["choices"][0]["message"]["content"] or "").strip(),
        "words": transcription.get("words") or [],
        "vtt": vtt,
        "alignment": (transcription.get("word_timestamp_alignment") or {}).get("status"),
    }


@contextmanager
def qwen_runner(root, language):
    import torch
    from qwen_asr import Qwen3ASRModel

    if not torch.cuda.is_available():
        raise RuntimeError("Qwen requires the CUDA PyTorch runtime for this benchmark")
    qwen = Qwen3ASRModel.from_pretrained(
        str(root / "qwen"), dtype=torch.bfloat16, device_map="cuda:0",
        max_inference_batch_size=1, max_new_tokens=512, local_files_only=True,
    )

    def transcribe(wav):
        result = qwen.transcribe(
            audio=str(wav), language={"en": "English"}.get(language, language)
        )
        return result[0].text.strip()

    yield transcribe


@contextmanager
def whisper_runner(exe, checkpoint, language):
    if not exe or not checkpoint:
        raise RuntimeError("Pass --whisper-exe and --whisper-model for the VoiceGecko baseline")
    command = [str(exe), "--server", "--model", str(checkpoint), "--language", language]
    with subprocess.Popen(
        command, cwd=exe.parent, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        stderr=None, text=True, encoding="utf-8", creationflags=NO_WINDOW,
    ) as proc:
        try:
            if not json.loads(proc.stdout.readline()).get("ready"):
                raise RuntimeError("WhisperSidecar failed to start")

            def transcribe(wav):
                proc.stdin.write(json.dumps({"path": str(wav)}) + "\n")
                proc.stdin.flush()
                result = json.loads(proc.stdout.readline())
                if result.get("error"):
                    raise RuntimeError(result["error"])
                return result["text"].strip()

            yield transcribe
        finally:
            if proc.poll() is None:
                proc.kill()


def measure(transcribe, wav):
    start = time.perf_counter()
    text = transcribe(wav)
    return {"text": text, "latencyMs": round((time.perf_counter() - start) * 1000)}


def serve(runner, output):
    def reply(message):
        print(json.dumps(message, ensure_ascii=True), file=output, flush=True)

    try:
        with runner as transcribe:
            reply({"ready": True})
            for line in sys.stdin:
                try:
                    request = json.loads(line)
                    wav = Path(request["path"]).resolve(strict=True)
                    options = request.get("options")
                    result = measure(transcribe, wav) if options is None else transcribe(wav, options)
                except Exception as exc:
                    result = {"error": str(exc)}
                reply(result)
    except Exception as exc:
        reply({"error": str(exc)})


def words(text):
    # WER ignores case and punctuation. Keep the original output in the report.
    return re.findall(r"\w+(?:'\w+)*", text.casefold().replace("’", "'"), re.UNICODE)


def distance(reference, hypothesis):
    row = list(range(len(hypothesis) + 1))
    for i, expected in enumerate(reference, 1):
        previous, row = row, [i]
        for j, heard in enumerate(hypothesis, 1):
            row.append(min(previous[j] + 1, row[-1] + 1, previous[j - 1] + (expected != heard)))
    return row[-1]


def benchmark(transcribe, corpus, repeats):
    clips = json.loads(corpus.read_text(encoding="utf-8"))["clips"]
    if not clips:
        raise ValueError("Corpus must contain at least one clip")
    inputs = []
    for clip in clips:
        wav = (corpus.parent / clip["file"]).resolve(strict=True)
        with wave.open(str(wav), "rb") as audio:
            if (audio.getnchannels(), audio.getframerate(), audio.getsampwidth()) != (1, 16000, 2):
                raise ValueError(f"Expected 16 kHz mono PCM16 WAV: {wav}")
            duration = audio.getnframes() / audio.getframerate()
        if not duration:
            raise ValueError(f"Audio is empty: {wav}")
        inputs.append((clip, wav, duration))

    # Rotate through the whole corpus between repeats, as consecutive dictations differ.
    samples = [[] for _ in inputs]
    for _ in range(repeats):
        for (_, wav, _), attempts in zip(inputs, samples):
            attempts.append(measure(transcribe, wav))

    results = []
    for (clip, _, duration), attempts in zip(inputs, samples):
        reference = words(clip["text"])
        results.append({
            "clipId": clip["clipId"], "seconds": duration,
            "reference": clip["text"], "referenceWords": len(reference),
            "wordErrors": distance(reference, words(attempts[0]["text"])), "attempts": attempts,
        })
    latency = sorted(attempt["latencyMs"] for clip in results for attempt in clip["attempts"])
    total_words = sum(clip["referenceWords"] for clip in results)
    if total_words == 0:
        raise ValueError("Corpus must contain reference words")
    return {
        "wer": sum(clip["wordErrors"] for clip in results) / total_words,
        "p50Ms": latency[(len(latency) - 1) * 50 // 100],
        "p95Ms": latency[(len(latency) * 95 + 99) // 100 - 1],
        "realTimeFactor": sum(latency) / (1000 * repeats * sum(clip["seconds"] for clip in results)),
        "clips": results,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", choices=MODELS)
    parser.add_argument("--model-root", type=Path, required=True)
    parser.add_argument("--language", default="en")
    parser.add_argument("--whisper-exe", type=Path)
    parser.add_argument("--whisper-model", type=Path)
    parser.add_argument("--draft-model", type=Path, help="Optional Nemotron DFlash2 GGUF")
    inputs = parser.add_mutually_exclusive_group(required=True)
    inputs.add_argument("--wav", type=Path)
    inputs.add_argument("--corpus", type=Path)
    inputs.add_argument("--serve", action="store_true")
    parser.add_argument("--repeats", type=int, default=3)
    args = parser.parse_args()
    if args.repeats < 1:
        parser.error("--repeats must be positive")
    if args.draft_model and not args.model.startswith("nemotron-"):
        parser.error("--draft-model requires a Nemotron decoder")
    os.environ.update(
        HF_HUB_OFFLINE="1", TRANSFORMERS_OFFLINE="1", HF_HUB_DISABLE_TELEMETRY="1",
        GRADIO_ANALYTICS_ENABLED="False",
    )
    output = sys.stdout
    # Keep upstream loader logs out of the machine-readable stdout stream.
    with redirect_stdout(sys.stderr):
        start = time.perf_counter()
        if args.model == "whisper":
            runner = whisper_runner(args.whisper_exe, args.whisper_model, args.language)
        elif args.model == "qwen3-asr-1.7b":
            runner = qwen_runner(args.model_root, args.language)
        else:
            runner = nemo_runner(args.model_root, args.model, args.language, args.draft_model)
        if args.serve:
            serve(runner, output)
            return
        with runner as transcribe:
            ready_ms = round((time.perf_counter() - start) * 1000)
            if args.wav:
                warmup_wav = args.wav.resolve(strict=True)
            else:
                clips = json.loads(args.corpus.read_text(encoding="utf-8"))["clips"]
                if not clips:
                    raise ValueError("Corpus must contain at least one clip")
                warmup_wav = (args.corpus.parent / clips[0]["file"]).resolve(strict=True)
            warmup = measure(transcribe, warmup_wav)
            result = (measure(transcribe, warmup_wav) if args.wav
                      else benchmark(transcribe, args.corpus, args.repeats))
    report = {
        "model": args.model,
        "draftModel": args.draft_model.name if args.draft_model else None,
        "readyMs": ready_ms,
        "firstInferenceMs": warmup["latencyMs"],
        **result,
    }
    print(json.dumps(report, ensure_ascii=True), file=output)


if __name__ == "__main__":
    main()
