use super::engine::{DictationEngine, EngineCapabilities, TranscriptionResult};
use super::model_lab::{self, NVFP4_ID, NVFP4_NAME};
use super::speech_tools::{self, SpeechOptions, SpeechOutput, TimedWord};
use super::whisper_sidecar;
use crate::audio::AudioData;
use crate::dictation::types::EngineId;
use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine};
use parking_lot::Mutex;
use reqwest::blocking::{multipart::Form, Client};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const STORE: &str = "dictation-engine.json";
const ENGINE_KEY: &str = "engine";
const SETUP_MESSAGE: &str = "Nemotron NVFP4 needs setup. Open Settings → Speed & accuracy to check the model or switch to Whisper.";
static GPU: Mutex<Option<Runner>> = Mutex::new(None);

pub struct NemotronEngine;

#[async_trait]
impl DictationEngine for NemotronEngine {
    fn id(&self) -> EngineId {
        EngineId::NemotronNvfp4
    }

    fn display_name(&self) -> &str {
        NVFP4_NAME
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            supports_streaming: false,
            requires_network: false,
            requires_gpu: true,
        }
    }

    fn is_available(&self, app: &AppHandle) -> bool {
        model_lab::nvfp4_ready(app)
    }

    async fn transcribe_batch(
        &self,
        app: &AppHandle,
        audio: Arc<AudioData>,
    ) -> Result<TranscriptionResult, String> {
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let start = Instant::now();
            let wav = whisper_sidecar::write_temp_wav(&audio.samples, audio.sample_rate)?;
            let options = speech_tools::dictation_options(&app);
            let result = transcribe(&app, NVFP4_ID, &wav, options.as_ref());
            let _ = std::fs::remove_file(wav);
            Ok(TranscriptionResult {
                text: result?.text,
                latency_ms: start.elapsed().as_millis() as u64,
                is_partial: false,
            })
        })
        .await
        .map_err(|error| error.to_string())?
    }
}

pub fn selected(app: &AppHandle) -> EngineId {
    app.store(STORE)
        .ok()
        .and_then(|store| store.get(ENGINE_KEY))
        .and_then(|value| value.as_str().and_then(EngineId::from_str_id))
        .unwrap_or(EngineId::InsanelyFastWhisper)
}

pub fn unavailable_reason(app: &AppHandle) -> Option<&'static str> {
    (!model_lab::nvfp4_ready(app)).then_some(SETUP_MESSAGE)
}

#[tauri::command]
pub fn get_dictation_engine(app: AppHandle) -> EngineId {
    selected(&app)
}

#[tauri::command]
pub fn get_nemotron_acceleration(app: AppHandle) -> Option<bool> {
    let gpu = GPU.try_lock()?;
    let runner = gpu.as_ref().filter(|runner| runner.model == NVFP4_ID)?;
    let files = model_lab::nemotron_files(&model_lab::model_root(&app).ok()?, NVFP4_ID, true)?;
    files.draft.map(|_| runner.draft)
}

#[tauri::command]
pub async fn retry_nemotron_acceleration(app: AppHandle) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut gpu = GPU.lock();
        if selected(&app) != EngineId::NemotronNvfp4 {
            return Err("Select Nemotron for everyday dictation first.".to_owned());
        }
        let files = model_lab::nemotron_files(&model_lab::model_root(&app)?, NVFP4_ID, true)
            .ok_or(SETUP_MESSAGE)?;
        if files.draft.is_none() {
            return Err("Install the DFlash2 draft model before enabling acceleration.".into());
        }
        if gpu.as_ref().is_some_and(|runner| !runner.draft) {
            gpu.take();
        }
        Ok(ensure_runner(&app, &mut gpu, NVFP4_ID)?.draft)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn set_dictation_engine(app: AppHandle, engine: EngineId) -> Result<EngineId, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut gpu = GPU.lock();
        if engine == EngineId::NemotronNvfp4 {
            ensure_runner(&app, &mut gpu, NVFP4_ID)?;
        }
        let store = app.store(STORE).map_err(|error| error.to_string())?;
        let previous = selected(&app);
        store.set(ENGINE_KEY, json!(engine));
        if let Err(error) = store.save() {
            store.set(ENGINE_KEY, json!(previous));
            if previous == EngineId::InsanelyFastWhisper {
                gpu.take();
            }
            return Err(error.to_string());
        }
        if engine == EngineId::InsanelyFastWhisper {
            gpu.take();
        }
        Ok(engine)
    })
    .await
    .map_err(|error| error.to_string())?
}

pub async fn prewarm(app: &AppHandle) -> Result<(), String> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut gpu = GPU.lock();
        if selected(&app) == EngineId::NemotronNvfp4 {
            ensure_runner(&app, &mut gpu, NVFP4_ID)?;
        }
        Ok(())
    })
    .await
    .map_err(|error| error.to_string())?
}

pub fn reserve_for_whisper() -> impl Drop {
    let mut gpu = GPU.lock();
    gpu.take();
    gpu
}

pub fn shutdown() {
    if let Some(mut gpu) = GPU.try_lock() {
        gpu.take();
    }
}

fn ensure_runner<'a>(
    app: &AppHandle,
    runner: &'a mut Option<Runner>,
    model: &'static str,
) -> Result<&'a mut Runner, String> {
    if runner
        .as_mut()
        .is_some_and(|runner| runner.model != model || !matches!(runner.child.try_wait(), Ok(None)))
    {
        runner.take();
    }
    if runner.is_none() {
        let root = model_lab::model_root(app)?;
        let files = model_lab::nemotron_files(&root, model, model == NVFP4_ID)
            .ok_or("Install the selected Nemotron model to run this transcription.")?;
        let draft = files.draft.is_some();
        whisper_sidecar::invalidate_server();
        let started = Runner::start(&root, model, draft).or_else(|error| {
            if !draft {
                return Err(error);
            }
            log::warn!(
                "Nemotron failed to start (DFlash2: {draft}), retrying with built-in decoding: {error}"
            );
            Runner::start(&root, model, false).map_err(|retry_error| {
                format!("Nemotron could not start after a retry: {retry_error}")
            })
        })?;
        return Ok(runner.insert(started));
    }
    Ok(runner.as_mut().expect("runner checked above"))
}

fn start_builtin(app: &AppHandle, model: &'static str) -> Result<Runner, String> {
    Runner::start(&model_lab::model_root(app)?, model, false)
}

pub fn transcribe(
    app: &AppHandle,
    model: &'static str,
    audio: &Path,
    options: Option<&SpeechOptions>,
) -> Result<SpeechOutput, String> {
    let mut gpu = GPU.lock();
    let runner = ensure_runner(app, &mut gpu, model)?;
    let draft = runner.draft;
    match runner.transcribe(audio, options) {
        Ok(text) => Ok(text),
        Err(error) if error.starts_with("Nemotron: NeMo HTTP 4") => Err(error),
        Err(error) => {
            gpu.take();
            log::warn!(
                "Nemotron inference failed (DFlash2: {draft}), restarting with built-in decoding: {error}"
            );
            let runner = start_builtin(app, model)
                .map_err(|retry_error| format!("Nemotron could not restart: {retry_error}"))?;
            let text = runner.transcribe(audio, options).map_err(|retry_error| {
                format!(
                    "Nemotron could not transcribe the recording after restarting: {retry_error}"
                )
            })?;
            *gpu = Some(runner);
            Ok(text)
        }
    }
}

struct Runner {
    child: Child,
    #[cfg(target_os = "windows")]
    _job: Option<std::os::windows::io::OwnedHandle>,
    client: Client,
    origin: String,
    token: String,
    decoder: String,
    diagnostics: std::path::PathBuf,
    draft: bool,
    model: &'static str,
}

impl Runner {
    fn start(root: &Path, model: &'static str, use_draft: bool) -> Result<Self, String> {
        let files = model_lab::nemotron_files(root, model, use_draft)
            .ok_or("The selected Nemotron model or native runtime is missing.")?;
        let port = TcpListener::bind(("127.0.0.1", 0))
            .and_then(|socket| socket.local_addr())
            .map_err(|error| format!("Could not allocate a local port for Nemotron: {error}"))?
            .port();
        let token = uuid::Uuid::new_v4().simple().to_string();
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(180))
            .build()
            .map_err(|error| error.to_string())?;
        let mut command = Command::new(&files.executable);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        command
            .args(["serve", "--host", "127.0.0.1", "--port"])
            .arg(port.to_string())
            .args(["--device", "cuda:0", "--asr-model"])
            .arg(&files.decoder)
            .arg("--asr.salm.encoder_path")
            .arg(&files.encoder)
            .args([
                "--asr.salm.max_sequences",
                "1",
                "--asr.salm.max_context",
                "4096",
                "--asr.salm.n_batch",
                "512",
                "--asr.salm.encoder_max_batch",
                "4",
            ])
            .env("NEMO_SPEECH_HTTP_API_KEY", &token)
            .current_dir(
                files
                    .executable
                    .parent()
                    .ok_or("Invalid NeMo runtime path")?,
            )
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        if let Some(draft) = &files.draft {
            command.arg("--asr.salm.dflash_path").arg(draft);
        }
        let diagnostics =
            std::env::temp_dir().join(format!("voicegecko-nemo-{}.log", uuid::Uuid::new_v4()));
        let log = File::create_new(&diagnostics).map_err(|error| error.to_string())?;
        let child = command.stderr(log).spawn().map_err(|error| {
            let _ = std::fs::remove_file(&diagnostics);
            format!("Could not launch the native Nemotron engine: {error}")
        })?;
        #[cfg(target_os = "windows")]
        let job = {
            use std::os::windows::io::AsRawHandle;
            super::process_job::bind_to_desktop(child.as_raw_handle())
                .inspect_err(|error| {
                    log::warn!("Could not attach Nemotron to the app lifetime: {error}")
                })
                .ok()
        };
        let mut runner = Self {
            child,
            #[cfg(target_os = "windows")]
            _job: job,
            client,
            origin: format!("http://127.0.0.1:{port}"),
            token,
            decoder: files
                .decoder
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            diagnostics,
            draft: files.draft.is_some(),
            model,
        };
        runner.wait_until_ready()?;
        Ok(runner)
    }

    fn wait_until_ready(&mut self) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(180);
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().map_err(|error| error.to_string())? {
                let detail = self.startup_log();
                return Err(format!(
                    "Nemotron exited during startup ({status}). {detail}"
                ));
            }
            let ready = self
                .client
                .get(format!("{}/ready", self.origin))
                .bearer_auth(&self.token)
                .timeout(Duration::from_secs(1))
                .send()
                .is_ok_and(|response| response.status().is_success());
            if ready {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        Err(format!(
            "Nemotron did not start in time. {}",
            self.startup_log()
        ))
    }

    fn startup_log(&self) -> String {
        let Ok(mut file) = File::open(&self.diagnostics) else {
            return String::new();
        };
        let length = file.metadata().map_or(0, |metadata| metadata.len());
        let mut bytes = Vec::new();
        if file
            .seek(SeekFrom::Start(length.saturating_sub(2048)))
            .is_ok()
        {
            let _ = file.take(2048).read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).trim().to_owned()
    }

    fn transcribe(
        &self,
        audio: &Path,
        options: Option<&SpeechOptions>,
    ) -> Result<SpeechOutput, String> {
        match options {
            Some(options) => self.transcribe_rich(audio, options),
            None => {
                let form = Form::new()
                    .text("language", "en")
                    .file("file", audio)
                    .map_err(|error| format!("Could not read the recording: {error}"))?;
                let reply = self.send(
                    self.client
                        .post(format!("{}/v1/audio/transcriptions", self.origin))
                        .multipart(form),
                )?;
                let text = reply["text"]
                    .as_str()
                    .ok_or("Nemotron returned no transcript")?;
                Ok(SpeechOutput {
                    text: text.trim().to_owned(),
                    words: Vec::new(),
                    vtt: None,
                    alignment: None,
                })
            }
        }
    }

    fn transcribe_rich(
        &self,
        audio: &Path,
        options: &SpeechOptions,
    ) -> Result<SpeechOutput, String> {
        const MAX_AUDIO_BYTES: usize = 180 * 1024 * 1024;
        let input =
            File::open(audio).map_err(|error| format!("Could not open the recording: {error}"))?;
        let mut bytes = Vec::new();
        input
            .take(MAX_AUDIO_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("Could not read the recording: {error}"))?;
        if bytes.len() > MAX_AUDIO_BYTES {
            return Err(
                "Choose an audio file under 180 MiB or export it as compressed FLAC.".into(),
            );
        }
        let format = audio
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let mut content = Vec::new();
        if let Some(instruction) = &options.instruction {
            content.push(json!({"type": "text", "text": instruction}));
        }
        content.push(json!({"type": "input_audio", "input_audio": {
            "format": format, "data": STANDARD.encode(bytes),
        }}));
        let mut body = json!({
            "model": self.decoder,
            "temperature": 0,
            "messages": [{"role": "user", "content": content}],
        });
        if let Some(language) = &options.language {
            body["language"] = json!(language);
        }
        if options.timestamps {
            body["word_timestamps"] = json!(true);
            body["subtitle_format"] = json!("vtt");
        }
        let mut reply = self.send(
            self.client
                .post(format!("{}/v1/chat/completions", self.origin))
                .json(&body),
        )?;
        let text = reply["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("Nemotron returned no transcript")?
            .trim()
            .to_owned();
        let transcription = &mut reply["transcription"];
        let words = match transcription["words"].take() {
            Value::Null => Vec::new(),
            words => serde_json::from_value::<Vec<TimedWord>>(words)
                .map_err(|error| format!("Could not read Nemotron word timestamps: {error}"))?,
        };
        let vtt = transcription["subtitles"]["text"].as_str().map(|text| {
            static SPEAKER_TAG: std::sync::LazyLock<regex::Regex> =
                std::sync::LazyLock::new(|| {
                    regex::Regex::new(r"</?v(?: [^>\r\n]+)?>")
                        .expect("valid WebVTT voice tag pattern")
                });
            if options.speakers {
                text.to_owned()
            } else {
                SPEAKER_TAG.replace_all(text, "").into_owned()
            }
        });
        let alignment = transcription["word_timestamp_alignment"]["status"]
            .as_str()
            .map(str::to_owned);
        Ok(SpeechOutput {
            text,
            words,
            vtt,
            alignment,
        })
    }

    fn send(&self, request: reqwest::blocking::RequestBuilder) -> Result<Value, String> {
        let response = request
            .bearer_auth(&self.token)
            .send()
            .map_err(|error| format!("Could not reach the local Nemotron engine: {error}"))?;
        let status = response.status();
        if !status.is_success() {
            let mut body = String::new();
            let _ = response.take(4096).read_to_string(&mut body);
            let detail = serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|reply| reply["error"]["message"].as_str().map(str::to_owned))
                .unwrap_or_else(|| body.trim().to_owned());
            return Err(format!("Nemotron: NeMo HTTP {}: {detail}", status.as_u16()));
        }
        response
            .json()
            .map_err(|error| format!("Could not read the local Nemotron response: {error}"))
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_file(&self.diagnostics);
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires installed Nemotron weights, a CUDA GPU and a spoken WAV test fixture"]
    fn native_nemotron_transcribes_with_and_without_options() {
        let root =
            std::path::PathBuf::from(std::env::var_os("VOICEGECKO_TEST_MODEL_ROOT").unwrap());
        let wav = std::path::PathBuf::from(std::env::var_os("VOICEGECKO_TEST_SPEECH_WAV").unwrap());
        let runner = Runner::start(&root, NVFP4_ID, true).expect("start Nemotron directly");
        let plain = runner.transcribe(&wav, None).expect("transcribe WAV");
        assert!(!plain.text.is_empty());
        let options = SpeechOptions {
            language: Some("en".into()),
            instruction: None,
            timestamps: true,
            speakers: false,
        };
        let rich = runner
            .transcribe(&wav, Some(&options))
            .expect("transcribe with timestamps");
        assert!(!rich.text.is_empty());
        assert!(!rich.words.is_empty());
        assert!(rich
            .vtt
            .as_deref()
            .is_some_and(|text| text.starts_with("WEBVTT")));
    }
}
