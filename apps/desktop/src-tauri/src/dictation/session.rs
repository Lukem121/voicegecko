use crate::audio::AudioData;
use crate::dictation::config::ModeConfig;
use crate::dictation::registry::EngineRegistry;
use crate::dictation::types::{
    DictationEvent, EngineId, InteractionMode, OutputTarget, SessionPhase, SessionStatus,
    StartSessionRequest,
};
use crate::inject::{clipboard, undo};
use crate::intent::profiles;
use crate::speech::{live_preview, nemotron, speech_tools, spoken_commands};
use parking_lot::Mutex;
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatusItem {
    pub id: String,
    pub name: String,
    pub available: bool,
    pub enabled: bool,
    pub supports_streaming: bool,
    pub unavailable_reason: Option<String>,
}

pub struct DictationSessionManager {
    registry: Arc<EngineRegistry>,
    active: Mutex<Option<ActiveSession>>,
    last_clip: Mutex<Option<Arc<AudioData>>>,
}

struct ActiveSession {
    session_id: String,
    mode: InteractionMode,
    engine_id: EngineId,
    output_target: OutputTarget,
    phase: SessionPhase,
    is_recording: bool,
    preview: Option<live_preview::LiveSession>,
    fast_finish: bool,
}

impl DictationSessionManager {
    pub fn new() -> Self {
        Self {
            registry: Arc::new(EngineRegistry::new()),
            active: Mutex::new(None),
            last_clip: Mutex::new(None),
        }
    }

    fn emit(&self, app: &AppHandle, event: DictationEvent) {
        let _ = app.emit(DictationEvent::event_name(), event);
    }

    fn emit_phase(&self, app: &AppHandle, session_id: &str, phase: SessionPhase) {
        self.emit(
            app,
            DictationEvent::PhaseChanged {
                session_id: session_id.to_string(),
                phase: format!("{:?}", phase).to_lowercase(),
            },
        );
    }

    pub fn start_session(
        &self,
        app: AppHandle,
        request: StartSessionRequest,
    ) -> Result<SessionStatus, String> {
        let mode = InteractionMode::from_str_id(&request.mode)
            .ok_or_else(|| format!("Unknown mode: {}", request.mode))?;

        let config = ModeConfig::for_mode(mode);
        let output_target = request
            .output_target
            .as_deref()
            .and_then(OutputTarget::from_str_id)
            .unwrap_or(config.output_target);
        let engine_id = nemotron::selected(&app);

        if output_target != OutputTarget::ScoreOnly {
            match engine_id {
                EngineId::InsanelyFastWhisper
                    if !crate::speech::whisper_sidecar::is_ready_for_app(&app)
                        && !crate::speech::whisper_sidecar::is_ready() =>
                {
                    return Err("Whisper is still setting up. Open Settings → Speed & accuracy to download a model, then try again.".into());
                }
                EngineId::NemotronNvfp4 => {
                    if let Some(reason) = nemotron::unavailable_reason(&app) {
                        return Err(reason.into());
                    }
                }
                _ => {}
            }
        }

        if let Some(pipeline) = request.audio_pipeline.clone() {
            let audio_state = app.state::<crate::audio::AudioState>();
            audio_state.set_pipeline_config(pipeline);
        }

        let dictionary =
            crate::dictation::dictionary_cache::get_cached_prompt(&app).or_else(|| {
                crate::db::open_db(&app)
                    .ok()
                    .and_then(|conn| crate::db::get_dictionary_prompt(&conn).ok().flatten())
            });
        crate::speech::transcription_hint::prepare_session(
            &app,
            request.dev_context.as_deref(),
            request.force_developer_profile.unwrap_or(false),
            dictionary.as_deref(),
        );

        let session_id = uuid::Uuid::new_v4().to_string();

        {
            let mut guard = self.active.lock();
            if guard.is_some() {
                return Err("Session already active".into());
            }
            let preferences = speech_tools::settings(&app);
            let show_preview = request
                .show_live_preview
                .unwrap_or(output_target != OutputTarget::ScoreOnly && preferences.live_preview);
            let fast_finish = output_target != OutputTarget::ScoreOnly && preferences.fast_finish;
            let preview = (show_preview || fast_finish)
                .then(|| live_preview::begin(&app, session_id.clone(), show_preview))
                .flatten();
            *guard = Some(ActiveSession {
                session_id: session_id.clone(),
                mode,
                engine_id,
                output_target,
                phase: SessionPhase::Recording,
                is_recording: true,
                preview,
                fast_finish,
            });
        }

        self.emit(
            &app,
            DictationEvent::SessionStarted {
                session_id: session_id.clone(),
                mode: mode.as_str().to_string(),
                engine_id: engine_id.as_str().to_string(),
                output_target: output_target.as_str().to_string(),
            },
        );
        self.emit(
            &app,
            DictationEvent::RecordingStarted {
                session_id: session_id.clone(),
            },
        );
        self.emit_phase(&app, &session_id, SessionPhase::Recording);

        if output_target != OutputTarget::ScoreOnly && engine_id == EngineId::NemotronNvfp4 {
            tauri::async_runtime::spawn(async move {
                if let Err(error) = nemotron::prewarm(&app).await {
                    log::warn!("Could not prewarm Nemotron during recording: {error}");
                }
            });
        }

        Ok(SessionStatus {
            session_id,
            phase: "recording".into(),
            mode: mode.as_str().into(),
            engine_id: engine_id.as_str().into(),
            is_recording: true,
        })
    }

    pub fn stop_session_and_transcribe(
        self: &Arc<Self>,
        app: AppHandle,
        audio_data: AudioData,
        captured_samples: usize,
    ) -> Result<(), String> {
        let (session_id, mode, engine_id, output_target, fast_stream) = {
            let mut guard = self.active.lock();
            let session = guard.as_mut().ok_or("No active session")?;
            session.is_recording = false;
            session.phase = SessionPhase::Transcribing;
            let preview = session.preview.take();
            (
                session.session_id.clone(),
                session.mode,
                session.engine_id,
                session.output_target,
                preview.filter(|_| session.fast_finish),
            )
        };

        self.emit_phase(&app, &session_id, SessionPhase::Transcribing);

        let audio_data = Arc::new(audio_data);
        *self.last_clip.lock() = Some(Arc::clone(&audio_data));

        if output_target == OutputTarget::ScoreOnly {
            self.finish_session(&app, &session_id);
            self.emit(
                &app,
                DictationEvent::SessionComplete {
                    session_id: session_id.clone(),
                    text: String::new(),
                },
            );
            self.emit_phase(&app, &session_id, SessionPhase::Done);
            return Ok(());
        }

        let manager = Arc::clone(self);
        let app_clone = app.clone();
        let sid = session_id.clone();

        tauri::async_runtime::spawn(async move {
            let streamed = if let Some(stream) = fast_stream {
                let start = std::time::Instant::now();
                match stream.finish(captured_samples).await {
                    Ok(text) => Some((text, start.elapsed().as_millis() as u64)),
                    Err(error) => {
                        log::warn!("Fast Finish is using the selected dictation model: {error}");
                        None
                    }
                }
            } else {
                None
            };
            if let Err(e) = manager
                .run_transcription_pipeline(
                    app_clone.clone(),
                    sid.clone(),
                    mode,
                    engine_id,
                    output_target,
                    audio_data,
                    streamed,
                )
                .await
            {
                manager.finish_session(&app_clone, &sid);
                manager.emit(
                    &app_clone,
                    DictationEvent::SessionError {
                        session_id: sid,
                        message: e,
                        recoverable: true,
                    },
                );
            }
        });

        Ok(())
    }

    async fn run_transcription_pipeline(
        &self,
        app: AppHandle,
        session_id: String,
        mode: InteractionMode,
        engine_id: EngineId,
        output_target: OutputTarget,
        audio_data: Arc<AudioData>,
        streamed: Option<(String, u64)>,
    ) -> Result<(), String> {
        let fast_finish = streamed.is_some();
        let (mut raw_text, latency_ms, result_engine) = if let Some((text, latency)) = streamed {
            (text, latency, "nemotron_streaming")
        } else {
            let engine = self
                .registry
                .get(engine_id)
                .ok_or_else(|| format!("Engine not found: {}", engine_id.as_str()))?;

            crate::speech::stt_log::info_fmt(
                "dictation",
                format!(
                    "Transcribing session {session_id} with {} ({} samples @ {} Hz)",
                    engine.display_name(),
                    audio_data.samples.len(),
                    audio_data.sample_rate
                ),
            );

            let result = engine
                .transcribe_batch(&app, audio_data)
                .await
                .map_err(|e| {
                    crate::speech::stt_log::error_fmt(
                        "dictation",
                        format!(
                            "Engine {} failed for session {session_id}: {e}",
                            engine.display_name()
                        ),
                    );
                    e
                })?;
            (result.text, result.latency_ms, engine_id.as_str())
        };

        crate::speech::stt_log::info_fmt(
            "dictation",
            format!("Session {session_id} transcript ready in {} ms", latency_ms),
        );

        if !self
            .active
            .lock()
            .as_ref()
            .is_some_and(|session| session.session_id == session_id)
        {
            return Ok(());
        }
        if raw_text.trim().is_empty() {
            return Err("No speech was detected. Check your microphone and try again.".into());
        }

        if let Some(action) = spoken_commands::match_spoken_command(&raw_text) {
            if action == "undo_last_dictation" {
                if let Some((_, previous, _, _)) = undo::pop_last() {
                    raw_text = previous;
                } else {
                    return Err("Nothing to undo".into());
                }
            } else if let Some(transformed) = spoken_commands::apply_text_command(action, &raw_text)
            {
                raw_text = transformed;
            }
        }

        self.emit(
            &app,
            DictationEvent::FinalTranscript {
                session_id: session_id.clone(),
                text: raw_text.clone(),
                engine_id: result_engine.to_string(),
                latency_ms,
            },
        );

        // Accuracy tests use score_only: score the raw Whisper transcript, skip polish/paste.
        let skip_inject = output_target == OutputTarget::ScoreOnly;
        let formatted = if fast_finish
            || skip_inject
            || (engine_id == EngineId::NemotronNvfp4 && speech_tools::uses_model_formatting(&app))
        {
            raw_text.clone()
        } else {
            self.apply_intent_if_enabled(&app, &raw_text).await
        };

        if formatted != raw_text {
            self.emit(
                &app,
                DictationEvent::FormattingStarted {
                    session_id: session_id.clone(),
                },
            );
            self.emit(
                &app,
                DictationEvent::FormattedText {
                    session_id: session_id.clone(),
                    text: formatted.clone(),
                },
            );
        }

        if !skip_inject {
            self.emit_phase(&app, &session_id, SessionPhase::Injecting);

            let previous_clipboard = clipboard::read_clipboard(&app).await;
            let pasted = self
                .inject_output(&app, &session_id, &formatted, output_target)
                .await?;

            undo::record_dictation(&session_id, &formatted, pasted, previous_clipboard);
        }

        let ctx = crate::context::window::gather_active_window_context();
        let profile = profiles::detect_profile(&raw_text).as_str();
        if let Ok(db) = crate::db::open_db(&app) {
            let _ = crate::db::save_dictation_rich(
                &db,
                &session_id,
                &raw_text,
                &formatted,
                profile,
                mode.as_str(),
                result_engine,
                latency_ms,
                Some(&ctx.title),
                ctx.process_name.as_deref(),
            );
        }

        if output_target != OutputTarget::BoxConfirmPaste {
            self.finish_session(&app, &session_id);
        } else if let Some(session) = self.active.lock().as_mut() {
            session.is_recording = false;
        }
        self.emit(
            &app,
            DictationEvent::SessionComplete {
                session_id: session_id.clone(),
                text: formatted.clone(),
            },
        );
        self.emit_phase(&app, &session_id, SessionPhase::Done);
        Ok(())
    }

    fn finish_session(&self, app: &AppHandle, session_id: &str) {
        let mut active = self.active.lock();
        if active
            .as_ref()
            .is_some_and(|session| session.session_id == session_id)
        {
            crate::speech::transcription_hint::clear_session(app);
            *active = None;
        }
    }

    pub async fn confirm_dictation_paste(
        &self,
        app: AppHandle,
        session_id: String,
        text: String,
    ) -> Result<(), String> {
        let awaiting = {
            let guard = self.active.lock();
            guard
                .as_ref()
                .map(|s| (s.session_id.clone(), s.output_target))
        };

        let Some((active_id, output_target)) = awaiting else {
            return Err("No session awaiting confirm".into());
        };

        if active_id != session_id {
            return Err("Session id mismatch".into());
        }

        if output_target != OutputTarget::BoxConfirmPaste {
            return Err("Session is not in confirm-paste mode".into());
        }

        let previous_clipboard = clipboard::read_clipboard(&app).await;
        clipboard::paste_text_from_main_window(&app, &text).await?;
        undo::record_dictation(&session_id, &text, true, previous_clipboard);

        self.emit(
            &app,
            DictationEvent::InjectionComplete {
                session_id: session_id.clone(),
                pasted: true,
            },
        );
        self.emit(
            &app,
            DictationEvent::SessionComplete {
                session_id: session_id.clone(),
                text: text.clone(),
            },
        );
        self.emit_phase(&app, &session_id, SessionPhase::Done);
        *self.active.lock() = None;
        Ok(())
    }

    pub async fn bootstrap_optional_engines(&self, app: &AppHandle) -> Result<(), String> {
        if nemotron::selected(app) == EngineId::NemotronNvfp4 {
            nemotron::prewarm(app).await
        } else {
            crate::speech::gpu_whisper::bootstrap_gpu_whisper(app).await
        }
    }

    pub async fn prewarm_engines(&self, app: &AppHandle) -> Result<(), String> {
        self.bootstrap_optional_engines(app).await
    }

    pub fn engine_status(&self, app: &AppHandle) -> Vec<EngineStatusItem> {
        self.registry
            .list()
            .into_iter()
            .filter_map(|id| {
                self.registry.get(id).map(|engine| {
                    let availability = crate::speech::engine_status::evaluate(app, id);
                    EngineStatusItem {
                        id: id.as_str().to_string(),
                        name: engine.display_name().to_string(),
                        available: availability.available,
                        enabled: true,
                        supports_streaming: engine.capabilities().supports_streaming,
                        unavailable_reason: availability.reason,
                    }
                })
            })
            .collect()
    }

    async fn apply_intent_if_enabled(&self, app: &AppHandle, text: &str) -> String {
        if !profiles::is_intent_enabled() {
            return text.to_string();
        }

        let dictionary = crate::dictation::dictionary_cache::get_cached_prompt(app).or_else(|| {
            crate::db::open_db(app)
                .ok()
                .and_then(|conn| crate::db::get_dictionary_prompt(&conn).ok().flatten())
        });

        let dev_context = crate::speech::transcription_hint::get_dev_context(app);

        profiles::format_with_intent(text, dictionary.as_deref(), dev_context.as_deref(), app)
            .await
            .unwrap_or_else(|_| text.to_string())
    }

    async fn inject_output(
        &self,
        app: &AppHandle,
        session_id: &str,
        text: &str,
        target: OutputTarget,
    ) -> Result<bool, String> {
        self.emit(
            app,
            DictationEvent::InjectionStarted {
                session_id: session_id.to_string(),
                target: target.as_str().to_string(),
            },
        );

        let pasted = match target {
            OutputTarget::PasteOnly | OutputTarget::BoxThenPaste => {
                if app
                    .get_webview_window("main")
                    .is_some_and(|window| window.is_focused().unwrap_or(false))
                {
                    clipboard::copy_to_clipboard(app, text).await?;
                    false
                } else {
                    clipboard::copy_and_paste_from_main_window(app, text).await?
                }
            }
            OutputTarget::BoxConfirmPaste | OutputTarget::BoxOnly => {
                clipboard::copy_to_clipboard(app, text).await?;
                false
            }
            OutputTarget::ScoreOnly => false,
        };

        self.emit(
            app,
            DictationEvent::InjectionComplete {
                session_id: session_id.to_string(),
                pasted,
            },
        );

        Ok(pasted)
    }

    pub fn get_status(&self) -> Option<SessionStatus> {
        self.active.lock().as_ref().map(|s| SessionStatus {
            session_id: s.session_id.clone(),
            phase: format!("{:?}", s.phase).to_lowercase(),
            mode: s.mode.as_str().into(),
            engine_id: s.engine_id.as_str().into(),
            is_recording: s.is_recording,
        })
    }

    pub fn cancel_session(&self, app: &AppHandle) -> Result<(), String> {
        crate::speech::transcription_hint::clear_session(app);
        let mut guard = self.active.lock();
        if guard.is_some() {
            *guard = None;
            Ok(())
        } else {
            Err("No active session".into())
        }
    }

    pub fn list_engines(&self, app: &AppHandle) -> Vec<(String, String, bool)> {
        self.registry
            .list()
            .into_iter()
            .filter_map(|id| {
                self.registry.get(id).map(|e| {
                    (
                        id.as_str().to_string(),
                        e.display_name().to_string(),
                        e.is_available(app),
                    )
                })
            })
            .collect()
    }

    pub fn last_compare_clip(&self) -> Result<Arc<AudioData>, String> {
        self.last_clip.lock().clone().ok_or_else(|| {
            "No recorded audio yet — dictate something first, then compare models".into()
        })
    }
}
