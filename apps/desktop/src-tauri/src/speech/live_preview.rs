use super::{model_lab, speech_tools};
use crate::{
    audio::{types::TARGET_SAMPLE_RATE, StreamingAudioHub},
    dictation::types::DictationEvent,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{net::TcpListener, sync::Arc, time::Duration};
use tauri::{AppHandle, Emitter, Manager};
use tokio::{
    io::AsyncWriteExt,
    process::{Child, Command},
    sync::{oneshot, Mutex},
    time,
};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Message},
};

const MODEL: &str = "streaming/nemotron-3.5-asr-streaming-0.6b.q8_0.gguf";
const MODEL_SIZE: u64 = 742_090_464;
const MODEL_SHA256: &str = "3fc991d3badad7277c11030a7519832cddaf2057aafed6d4b25147e953a070b1";
const MODEL_URL: &str = "https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b/resolve/ea30d66debe3740a08b573244286791d423d6b3e/nemotron-3.5-asr-streaming-0.6b.q8_0.gguf";
const DELTA: &str = "conversation.item.input_audio_transcription.delta";
const COMPLETED: &str = "conversation.item.input_audio_transcription.completed";
const COMMITTED: &str = "input_audio_buffer.committed";
const FINALIZE_TIMEOUT: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub struct LivePreview(Mutex<Option<Server>>);

impl LivePreview {
    pub fn shutdown(&self) {
        if let Ok(mut server) = self.0.try_lock() {
            server.take();
        }
    }
}

pub fn prewarm(app: &AppHandle) {
    let preferences = speech_tools::settings(app);
    if !(preferences.fast_finish || preferences.live_preview) || !available(app) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = get_server(&app).await {
            log::warn!("Could not prewarm the local streaming model: {error}");
        }
    });
}

pub struct LiveSession {
    // Dropping the sender stops a recording's connection, including while the runtime starts.
    _stop: oneshot::Sender<()>,
    finish: Option<oneshot::Sender<FinishRequest>>,
}

struct FinishRequest {
    captured_samples: usize,
    result: oneshot::Sender<Result<String, String>>,
}

impl LiveSession {
    pub async fn finish(mut self, captured_samples: usize) -> Result<String, String> {
        let (result, response) = oneshot::channel();
        self.finish
            .take()
            .ok_or("Fast Finish is unavailable.")?
            .send(FinishRequest {
                captured_samples,
                result,
            })
            .map_err(|_| "The live speech engine disconnected before Stop.")?;
        time::timeout(FINALIZE_TIMEOUT, response)
            .await
            .map_err(|_| "The live speech engine did not finalize in time.")?
            .map_err(|_| "The live speech engine did not return a final transcript.")?
    }
}

pub fn available(app: &AppHandle) -> bool {
    cfg!(target_os = "windows")
        && model_lab::model_root(app).is_ok_and(|root| {
            model_lab::nemo_executable(&root).is_file()
                && root
                    .join(MODEL)
                    .metadata()
                    .is_ok_and(|metadata| metadata.is_file() && metadata.len() == MODEL_SIZE)
        })
}

pub fn runtime_available(app: &AppHandle) -> bool {
    cfg!(target_os = "windows")
        && model_lab::model_root(app).is_ok_and(|root| model_lab::nemo_executable(&root).is_file())
}

#[tauri::command]
pub async fn download_live_preview_model(app: AppHandle) -> Result<(), String> {
    static DOWNLOAD: Mutex<()> = Mutex::const_new(());
    let _download = DOWNLOAD
        .try_lock()
        .map_err(|_| "A live model download is already running.")?;
    if available(&app) {
        return Ok(());
    }
    if !runtime_available(&app) {
        return Err("Set up the Windows NeMo runtime first.".into());
    }
    let destination = model_lab::model_root(&app)?.join(MODEL);
    let temporary = destination.with_extension("gguf.part");
    let result = async {
        let parent = destination
            .parent()
            .ok_or("Missing streaming model directory")?;
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| error.to_string())?;
        let response = reqwest::Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(600))
            .build()
            .map_err(|error| error.to_string())?
            .get(MODEL_URL)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|error| format!("Could not download the live model: {error}"))?;
        let mut bytes = response.bytes_stream();
        let mut file = tokio::fs::File::create(&temporary)
            .await
            .map_err(|error| error.to_string())?;
        let mut checksum = Sha256::new();
        let mut size = 0;
        while let Some(chunk) = bytes.next().await {
            let chunk = chunk.map_err(|error| error.to_string())?;
            size += chunk.len() as u64;
            if size > MODEL_SIZE {
                return Err("Unexpected size for the live model.".into());
            }
            checksum.update(&chunk);
            file.write_all(&chunk)
                .await
                .map_err(|error| error.to_string())?;
        }
        file.flush().await.map_err(|error| error.to_string())?;
        drop(file);
        if size != MODEL_SIZE || format!("{:x}", checksum.finalize()) != MODEL_SHA256 {
            return Err("The downloaded live model failed integrity verification.".into());
        }
        tokio::fs::rename(&temporary, &destination)
            .await
            .map_err(|error| error.to_string())
    }
    .await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(temporary).await;
    }
    result
}

pub fn begin(app: &AppHandle, session_id: String, show_preview: bool) -> Option<LiveSession> {
    if !available(app) {
        return None;
    }
    let hub = app.state::<Arc<StreamingAudioHub>>().inner().clone();
    hub.enable();
    let (stop, mut stopped) = oneshot::channel();
    let (finish, finish_request) = oneshot::channel();
    let app = app.clone();
    let language = speech_tools::settings(&app).language;
    tauri::async_runtime::spawn(async move {
        let result = tokio::select! {
            biased;
            _ = &mut stopped => return,
            result = stream(&app, &session_id, &language, hub, show_preview, finish_request) => result,
        };
        if let Err(error) = result {
            let _ = app.emit(
                DictationEvent::event_name(),
                DictationEvent::LivePreviewError {
                    session_id,
                    message: error,
                },
            );
        }
    });
    Some(LiveSession {
        _stop: stop,
        finish: Some(finish),
    })
}

struct Server {
    child: Child,
    #[cfg(target_os = "windows")]
    _job: Option<std::os::windows::io::OwnedHandle>,
    port: u16,
    token: String,
}

impl Server {
    async fn start(root: &std::path::Path) -> Result<Self, String> {
        let runtime = model_lab::nemo_executable(root);
        let port = TcpListener::bind(("127.0.0.1", 0))
            .and_then(|socket| socket.local_addr())
            .map_err(|error| error.to_string())?
            .port();
        let token = format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        let mut command = Command::new(&runtime);
        #[cfg(target_os = "windows")]
        command.creation_flags(0x0800_0000);
        let mut child = command
            .args([
                "serve",
                "--device",
                "cpu",
                "--threads",
                "2",
                "--host",
                "127.0.0.1",
                "--port",
            ])
            .arg(port.to_string())
            .arg("--asr-model")
            .arg(root.join(MODEL))
            .env("NEMO_SPEECH_HTTP_API_KEY", &token)
            .current_dir(runtime.parent().ok_or("Missing runtime directory")?)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| format!("Could not start the live speech engine: {error}"))?;
        #[cfg(target_os = "windows")]
        let job = child.raw_handle().and_then(|handle| {
            super::process_job::bind_to_desktop(handle)
                .inspect_err(|error| {
                    log::warn!("Could not attach live speech to the app lifetime: {error}")
                })
                .ok()
        });
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(1))
            .build()
            .map_err(|error| error.to_string())?;
        let ready = format!("http://127.0.0.1:{port}/ready");
        time::timeout(Duration::from_secs(30), async {
            loop {
                if child
                    .try_wait()
                    .map_err(|error| error.to_string())?
                    .is_some()
                {
                    return Err("The live speech engine stopped before it was ready.".into());
                }
                if let Ok(response) = client.get(&ready).bearer_auth(&token).send().await {
                    if response.status().is_success()
                        && response
                            .json::<serde_json::Value>()
                            .await
                            .is_ok_and(|reply| reply["ready"].as_bool() == Some(true))
                    {
                        return Ok::<_, String>(());
                    }
                }
                time::sleep(Duration::from_millis(150)).await;
            }
        })
        .await
        .map_err(|_| "The live speech engine took too long to start.")??;
        Ok(Self {
            child,
            #[cfg(target_os = "windows")]
            _job: job,
            port,
            token,
        })
    }
}

#[derive(Deserialize)]
struct RealtimeEvent {
    #[serde(rename = "type")]
    event: String,
    delta: Option<String>,
    transcript: Option<String>,
}

async fn get_server(app: &AppHandle) -> Result<(u16, String), String> {
    let manager = app.state::<LivePreview>();
    let mut server = manager.0.lock().await;
    if server
        .as_mut()
        .is_some_and(|server| !matches!(server.child.try_wait(), Ok(None)))
    {
        server.take();
    }
    if server.is_none() {
        *server = Some(Server::start(&model_lab::model_root(app)?).await?);
    }
    let server = server
        .as_ref()
        .ok_or("The live speech engine did not start.")?;
    Ok((server.port, server.token.clone()))
}

async fn stream(
    app: &AppHandle,
    session_id: &str,
    language: &str,
    audio: Arc<StreamingAudioHub>,
    show_preview: bool,
    finish: oneshot::Receiver<FinishRequest>,
) -> Result<(), String> {
    let (port, token) = get_server(app).await?;
    let preview = |text| {
        let _ = app.emit(
            DictationEvent::event_name(),
            DictationEvent::PartialTranscript {
                session_id: session_id.into(),
                text,
                is_final: false,
            },
        );
    };
    stream_audio(
        port,
        &token,
        language,
        audio,
        show_preview.then_some(preview),
        finish,
    )
    .await
}

async fn stream_audio(
    port: u16,
    token: &str,
    language: &str,
    audio: Arc<StreamingAudioHub>,
    preview: Option<impl Fn(String)>,
    mut finish: oneshot::Receiver<FinishRequest>,
) -> Result<(), String> {
    let mut request = format!("ws://127.0.0.1:{port}/v1/audio/transcriptions/realtime")
        .into_client_request()
        .map_err(|error| error.to_string())?;
    request.headers_mut().insert(
        "Authorization",
        format!("Bearer {token}")
            .parse()
            .map_err(|_| "Invalid local speech token")?,
    );
    let (mut socket, _) = time::timeout(Duration::from_secs(5), connect_async(request))
        .await
        .map_err(|_| "The live speech engine did not answer.")?
        .map_err(|error| format!("Could not connect to live speech: {error}"))?;
    socket.send(Message::Text(json!({
        "type": "session.update", "session": {"language": if language == "en" { "en-US" } else { language }, "sample_rate": TARGET_SAMPLE_RATE},
    }).to_string().into())).await.map_err(|error| error.to_string())?;

    let mut capture_interval = time::interval(Duration::from_millis(120));
    capture_interval.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    let mut cursor = 0;
    let mut utterance = String::new();
    let mut committed = String::new();
    let mut pending = None;

    loop {
        tokio::select! {
            _ = capture_interval.tick(), if pending.is_none() => {
                flush_audio(&audio, &mut cursor, &mut socket).await?;
            }
            request = &mut finish, if pending.is_none() => {
                let Ok(request) = request else { return Ok(()); };
                flush_audio(&audio, &mut cursor, &mut socket).await?;
                if cursor != request.captured_samples as u64 {
                    let _ = request.result.send(Err("The live engine did not receive the full recording.".into()));
                    return Ok(());
                }
                socket.send(Message::Text(json!({"type": "input_audio_buffer.commit"}).to_string().into()))
                    .await.map_err(|error| error.to_string())?;
                pending = Some(request.result);
            }
            event = socket.next() => {
                let message = event.ok_or("The live speech engine disconnected.")?.map_err(|error| error.to_string())?;
                if message.is_close() { return Err("The live speech engine closed the connection.".into()); }
                let Message::Text(data) = message else { continue; };
                let event = serde_json::from_str::<RealtimeEvent>(&data).map_err(|error| error.to_string())?;
                match event.event.as_str() {
                    DELTA => {
                        let Some(delta) = event.delta.filter(|text| !text.is_empty()) else { continue; };
                        utterance.push_str(&delta);
                    }
                    COMPLETED => {
                        let final_text = event.transcript.as_deref().unwrap_or(&utterance).trim();
                        if !final_text.is_empty() {
                            if !committed.is_empty() { committed.push(' '); }
                            committed.push_str(final_text);
                        }
                        utterance.clear();
                    }
                    COMMITTED => {
                        if let Some(result) = pending.take() {
                            let text = if utterance.is_empty() && !committed.is_empty() {
                                Ok(committed)
                            } else {
                                Err("The live engine did not confirm a complete transcript.".into())
                            };
                            let _ = result.send(text);
                            return Ok(());
                        }
                        continue;
                    }
                    "error" => return Err("The live speech engine could not transcribe this recording.".into()),
                    _ => continue,
                }
                if let Some(preview) = &preview {
                    let committed_tail = preview_tail(&committed);
                    let utterance_tail = preview_tail(&utterance);
                    let visible = format!("{committed_tail} {utterance_tail}");
                    preview(preview_tail(visible.trim()).to_owned());
                }
            }
        }
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires the installed streaming model and a 16 kHz mono PCM16 speech fixture"]
    async fn commits_the_last_samples_and_returns_the_confirmed_transcript() {
        let root =
            std::path::PathBuf::from(std::env::var_os("VOICEGECKO_TEST_MODEL_ROOT").unwrap());
        let wav = std::env::var_os("VOICEGECKO_TEST_SPEECH_WAV").unwrap();
        let mut wav = hound::WavReader::open(wav).unwrap();
        assert_eq!(wav.spec().sample_rate, TARGET_SAMPLE_RATE);
        assert_eq!(wav.spec().channels, 1);
        let samples: Vec<f32> = wav
            .samples::<i16>()
            .map(|s| s.unwrap() as f32 / 32768.0)
            .collect();
        let server = Server::start(&root)
            .await
            .expect("start local streaming server");
        let hub = Arc::new(StreamingAudioHub::new());
        hub.enable();
        let (finish, requested) = oneshot::channel();
        let audio = hub.clone();
        let worker = tokio::spawn(async move {
            stream_audio(
                server.port,
                &server.token,
                "en",
                audio,
                None::<fn(String)>,
                requested,
            )
            .await
        });
        for chunk in samples.chunks(1920) {
            hub.push_resampled_mono(chunk);
            let duration = Duration::from_secs_f64(chunk.len() as f64 / TARGET_SAMPLE_RATE as f64);
            time::sleep(duration).await;
        }
        hub.disable();
        let stopped_at = std::time::Instant::now();
        let (result, reply) = oneshot::channel();
        assert!(finish
            .send(FinishRequest {
                captured_samples: samples.len(),
                result
            })
            .is_ok());
        let text = time::timeout(FINALIZE_TIMEOUT, reply)
            .await
            .expect("finalize before fallback")
            .expect("receive final transcript")
            .expect("complete recording received");
        let words = text.split_whitespace().count();
        let seconds = samples.len() as f64 / TARGET_SAMPLE_RATE as f64;
        assert!(
            text.to_ascii_lowercase()
                .trim_end_matches(['.', '!', '?'])
                .ends_with("gospel"),
            "missing final word"
        );
        assert!(
            words > seconds as usize * 2,
            "only {words} words for {seconds:.1} seconds"
        );
        eprintln!(
            "Streaming model finalized {seconds:.1} seconds and {words} words in {} ms",
            stopped_at.elapsed().as_millis()
        );
        worker.await.unwrap().unwrap();
    }
}

fn preview_tail(text: &str) -> &str {
    text.char_indices()
        .rev()
        .nth(999)
        .map_or(text, |(start, _)| &text[start..])
}

async fn flush_audio(
    audio: &StreamingAudioHub,
    cursor: &mut u64,
    socket: &mut (impl futures_util::Sink<Message, Error = tokio_tungstenite::tungstenite::Error>
              + Unpin),
) -> Result<(), String> {
    let (samples, next) = audio.read_since(*cursor);
    if next.saturating_sub(*cursor) != samples.len() as u64 {
        return Err("The live engine fell behind the recording.".into());
    }
    *cursor = next;
    for chunk in samples.chunks(3840) {
        let pcm = chunk
            .iter()
            .flat_map(|sample| ((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes())
            .collect::<Vec<_>>();
        socket
            .send(Message::Binary(pcm.into()))
            .await
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}
