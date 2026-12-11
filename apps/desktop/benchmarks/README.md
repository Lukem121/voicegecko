
# VoiceGecko speech model benchmarks

## Compare a recording in VoiceGecko

Open **Settings → Speed & accuracy**, check the models you want to compare,
and record a short clip. Type a verbatim reference transcript. The app sends
the same mono PCM audio to each selected model in sequence and displays the
transcript, word edits, warm latency and first-run time. The lab keeps audio in
memory between comparisons and uses temporary WAV files for inference.

Choose **Use Nemotron NVFP4 for dictation** under **Everyday dictation** to use
the installed NVFP4 model for hotkey and in-app dictation. VoiceGecko remembers
the choice and keeps the model loaded on the GPU. Comparing models frees that
GPU memory, and the next dictation loads NVFP4 again. **Switch to Whisper**
restores your selected Whisper model. Qwen and IQ4_NL are available for comparison.

## Speech Studio

In **Settings → Speech Studio**, open a WAV, FLAC or MP3, make a recording,
or use the last recorded clip. Choose transcription, spoken translation, or a
question about the audio. Transcription can include speaker labels, word timings,
and WebVTT subtitles. The result can be edited, copied or saved locally. Save a
corrected spelling to your local dictionary when you want to reuse it.

In **Speed & accuracy → Dictation options**, enable dictionary hints, choose the
Nemotron transcript style or language, and turn on the live preview. VoiceGecko
uses NVIDIA's CPU streaming model for the draft shown while you speak. Your
selected everyday dictation engine produces the final text.

## Prepare the Windows speech models

Install [uv](https://docs.astral.sh/uv/getting-started/installation/) and use a
current NVIDIA driver. From the repository root in PowerShell:

```powershell
& ./apps/desktop/benchmarks/scripts/setup-model-lab.ps1 -Models Qwen,NVFP4,IQ4_NL,Streaming
```

The script installs the runtimes and model weights under
**%LOCALAPPDATA%\VoiceGecko\model-lab**. Select only the variants you want.
Qwen uses its official BF16 weights via CUDA PyTorch. Nemotron uses the native
NeMo-Speech.cpp CUDA runtime and shares the 1.67 GB encoder across both
decoders. NVFP4 is for Blackwell GPUs, including the RTX 5090. IQ4_NL also
supports earlier CUDA GPUs. See the [NVIDIA model card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Transcribe-30B-A4B-GGUF)
and [Qwen model card](https://huggingface.co/Qwen/Qwen3-ASR-1.7B) for their
hardware requirements and licenses.

After setup, the lab runs offline. NeMo briefly starts an authenticated
loopback listener on a temporary port and releases it after each comparison.

## Run a repeatable corpus comparison

Prepare a corpus JSON using [ground_truth.json](corpus/ground_truth.json) as a
template. Put the referenced 16 kHz mono PCM16 WAVs alongside it. Include short
dictation, technical names, punctuation, filler words and realistic microphone
noise. Keep the same clips and verbatim references across engines.

```powershell
$root = "$env:LOCALAPPDATA/VoiceGecko/model-lab"
$runner = './apps/desktop/src-tauri/resources/model-lab/run_asr.py'
$python = "$root/qwen-runtime/Scripts/python.exe"
$corpus = './apps/desktop/benchmarks/corpus/ground_truth.json'
$whisper = "$env:LOCALAPPDATA/Voice Gecko/resources/binaries/whisper-sidecar/win-x64/WhisperSidecar.exe"
$weights = "$env:APPDATA/com.voicegecko.desktop/models/ggml-large-v3-turbo-q5_0.bin"

& $python $runner whisper --model-root $root --corpus $corpus --whisper-exe $whisper --whisper-model $weights
& $python $runner qwen3-asr-1.7b --model-root $root --corpus $corpus
& $python $runner nemotron-iq4-nl --model-root $root --corpus $corpus
& $python $runner nemotron-nvfp4 --model-root $root --corpus $corpus
```

Use the Whisper weights selected in your own app. Each run loads one runtime,
warms it on the first clip, then rotates through the corpus three times by default.
The JSON report contains startup and first-inference times, warm p50 and p95,
the ratio of transcription time to audio duration, aggregate word error rate,
and all transcripts. Aggregate WER divides total edits by total reference
words. The normalizer ignores case and punctuation, so use the raw
transcripts to judge formatting, names, commands and numbers. Run the models
one at a time with other GPU workloads idle.

To reproduce the 12-clip public smoke test, run
`apps/desktop/benchmarks/scripts/prepare-smoke-corpus.ps1` with FFmpeg installed.
Set `$corpus = "$root/librispeech-smoke/truth.json"` and run the commands above
with `--repeats 5`. The clips come from the [LibriSpeech development subset](https://huggingface.co/datasets/hf-internal-testing/librispeech_asr_dummy),
licensed [CC BY 4.0](https://www.openslr.org/12/). Record your own dictation
sample to guide the model you use daily.

Engine Lab tries DFlash2 for NVFP4 when the draft weights are installed. It
uses built-in decoding if the draft configuration fails. Add `-WithDraft`
to the setup command to download those weights. For a corpus benchmark,
compare the built-in multi-token predictor with DFlash2 by passing the
draft GGUF path with `--draft-model` on the second run.
