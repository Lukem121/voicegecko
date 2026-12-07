pub mod engine_status;
pub mod download_events;
pub mod engine;
pub mod gpu_whisper;
pub mod models;
pub mod nemotron;
pub mod live_preview;
pub mod speech_tools;
pub mod spoken_commands;
pub mod stt_log;
pub mod transcription_hint;
pub mod whisper_sidecar;
pub mod model_lab;
#[cfg(target_os = "windows")]
mod process_job;
