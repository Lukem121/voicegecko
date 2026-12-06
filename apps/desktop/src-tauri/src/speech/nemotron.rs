use super::engine::{DictationEngine, EngineCapabilities, TranscriptionResult};
use super::model_lab::{self, NVFP4_ID, NVFP4_NAME};
use super::speech_tools::{self, SpeechOptions, SpeechOutput, TimedWord};
use super::whisper_sidecar;
use crate::audio::AudioData;
use crate::dictation::types::EngineId;
use async_trait::async_trait;
use parking_lot::Mutex;
use serde::Deserialize;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::time::Instant;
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
        if !model_lab::comparison_ready(app, model) {
            return Err("Install the selected Nemotron model to run this transcription.".into());
        }
        whisper_sidecar::invalidate_server();
        let (command, draft) = model_lab::runtime_command(app, model, model == NVFP4_ID)?;
        let started = Runner::start(command, model, draft).or_else(|error| {
            if !draft && !error.starts_with("Nemotron worker closed its output") {
                return Err(error);
            }
            log::warn!(
                "Nemotron failed to start (DFlash2: {draft}), retrying with built-in decoding: {error}"
            );
            start_builtin(app, model).map_err(|retry_error| {
                format!("Nemotron could not start after a retry: {retry_error}")
            })
        })?;
        return Ok(runner.insert(started));
    }
    Ok(runner.as_mut().expect("runner checked above"))
}

fn start_builtin(app: &AppHandle, model: &'static str) -> Result<Runner, String> {
    let (command, _) = model_lab::runtime_command(app, model, false)?;
    Runner::start(command, model, false)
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
            let mut runner = start_builtin(app, model).map_err(|retry_error| {
                format!("Nemotron could not restart: {retry_error}")
            })?;
            let text = runner.transcribe(audio, options).map_err(|retry_error| {
                format!("Nemotron could not transcribe the recording after restarting: {retry_error}")
            })?;
            *gpu = Some(runner);
            Ok(text)
        }
    }
}

struct Runner {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    draft: bool,
    model: &'static str,
}

#[derive(Deserialize)]
struct Reply {
    ready: Option<bool>,
    text: Option<String>,
    error: Option<String>,
    #[serde(default)]
    words: Vec<TimedWord>,
    vtt: Option<String>,
    alignment: Option<String>,
}

impl Runner {
    fn start(mut command: Command, model: &'static str, draft: bool) -> Result<Self, String> {
        let mut child = command
            .arg("--serve")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("Could not start Nemotron: {error}"))?;
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().expect("stdout was piped"));
        let mut runner = Self {
            child,
            input,
            output,
            draft,
            model,
        };
        if runner.read_reply()?.ready == Some(true) {
            Ok(runner)
        } else {
            Err("Nemotron did not report ready".into())
        }
    }

    fn transcribe(
        &mut self,
        audio: &Path,
        options: Option<&SpeechOptions>,
    ) -> Result<SpeechOutput, String> {
        let input = self.input.as_mut().expect("stdin was piped");
        writeln!(input, "{}", json!({"path": audio, "options": options}))
            .map_err(|error| format!("Could not send audio to Nemotron: {error}"))?;
        let reply = self.read_reply()?;
        Ok(SpeechOutput {
            text: reply.text.ok_or("Nemotron returned no transcript")?,
            words: reply.words,
            vtt: reply.vtt,
            alignment: reply.alignment,
        })
    }

    fn read_reply(&mut self) -> Result<Reply, String> {
        let mut line = String::new();
        if self
            .output
            .read_line(&mut line)
            .map_err(|error| error.to_string())?
            == 0
        {
            let reason = self
                .child
                .try_wait()
                .ok()
                .flatten()
                .map(|status| format!(" ({status})"))
                .unwrap_or_default();
            return Err(format!("Nemotron worker closed its output{reason}"));
        }
        let reply: Reply = serde_json::from_str(&line)
            .map_err(|error| format!("Invalid Nemotron response: {error}"))?;
        if let Some(error) = reply.error {
            return Err(format!("Nemotron: {error}"));
        }
        Ok(reply)
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        // EOF lets the Python runner stop and reap its NeMo subprocess.
        self.input.take();
        let _ = self.child.wait();
    }
}
