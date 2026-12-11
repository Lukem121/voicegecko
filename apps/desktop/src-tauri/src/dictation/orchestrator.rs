use std::sync::Arc;
use tauri::Manager;

use crate::audio::types::PcmBuffer;
use crate::dictation::session::DictationSessionManager;

pub struct DictationOrchestrator;

impl DictationOrchestrator {
    pub fn finish_capture(
        app: tauri::AppHandle,
        pcm: PcmBuffer,
        captured_samples: usize,
    ) -> Result<(), String> {
        let manager = app.state::<Arc<DictationSessionManager>>().inner().clone();
        manager.stop_session_and_transcribe(app, pcm, captured_samples)
    }

    pub fn cancel(app: &tauri::AppHandle) {
        if let Some(manager) = app.try_state::<Arc<DictationSessionManager>>() {
            let _ = manager.cancel_session(app);
        }
    }
}
