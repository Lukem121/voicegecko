use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use tauri::{AppHandle, Emitter, Manager};

use crate::speech::stt_log;

const ENGINE: &str = "gpu_whisper";
const SIDECAR_VERSION: &str = "whisper-sidecar-v3";
const VERSION_MARKER: &str = ".whisper-sidecar-version";
const FALLBACK_MODEL_IDS: &[&str] = &["small.en", "base.en", "large-v3-turbo"];

struct PersistentSidecar {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    model_path: PathBuf,
}

static SERVER: Lazy<Mutex<Option<PersistentSidecar>>> = Lazy::new(|| Mutex::new(None));

pub fn sidecar_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("voicegecko")
        .join("sidecars")
        .join("whisper")
}

fn sidecar_exe_in(dir: &Path) -> PathBuf {
    dir.join("WhisperSidecar.exe")
}

pub fn sidecar_exe() -> PathBuf {
    sidecar_exe_in(&active_sidecar_dir())
}

fn exe_sidecar_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("resources/binaries/whisper-sidecar/win-x64"));
            candidates.push(dir.join("resources/resources/binaries/whisper-sidecar/win-x64"));
            candidates.push(dir.join("binaries/whisper-sidecar/win-x64"));
            candidates.push(dir.join("whisper-sidecar/win-x64"));
        }
    }
    candidates.push(PathBuf::from(
        "apps/desktop/src-tauri/resources/binaries/whisper-sidecar/win-x64",
    ));
    candidates.push(PathBuf::from(
        "src-tauri/resources/binaries/whisper-sidecar/win-x64",
    ));
    candidates
}

fn find_bundled_sidecar(app: Option<&AppHandle>) -> Option<PathBuf> {
    let mut candidates = exe_sidecar_candidates();
    if let Some(app) = app {
        candidates.extend(bundled_sidecar_dir_candidates(app));
    }
    candidates.into_iter().find(|dir| sidecar_layout_valid(dir))
}

fn find_valid_sidecar_dir() -> Option<PathBuf> {
    if sidecar_layout_valid(&sidecar_dir()) {
        return Some(sidecar_dir());
    }
    find_bundled_sidecar(None)
}

fn active_sidecar_dir() -> PathBuf {
    find_valid_sidecar_dir().unwrap_or_else(sidecar_dir)
}

fn local_sidecar_ready() -> bool {
    sidecar_layout_valid(&sidecar_dir()) && sidecar_version_matches()
}

fn version_marker_path() -> PathBuf {
    sidecar_dir().join(VERSION_MARKER)
}

fn sidecar_version_matches() -> bool {
    fs::read_to_string(version_marker_path())
        .map(|contents| contents.trim() == SIDECAR_VERSION)
        .unwrap_or(false)
}

pub fn whisper_model_path() -> Option<PathBuf> {
    crate::modules::model_manager::legacy_whisper_model_path()
}

pub fn selected_model_id(app: &AppHandle) -> String {
    crate::modules::model_manager::get_gpu_whisper_model_id(app.clone()).unwrap_or_else(|_| {
        crate::modules::model_manager::DEFAULT_GPU_WHISPER_MODEL_ID.to_string()
    })
}

pub fn whisper_model_path_for_app(app: &AppHandle) -> Option<PathBuf> {
    let model_id = selected_model_id(app);
    if let Some(path) = crate::modules::model_manager::model_file_path(app, &model_id) {
        return Some(path);
    }
    for id in FALLBACK_MODEL_IDS {
        if let Some(path) = crate::modules::model_manager::model_file_path(app, id) {
            return Some(path);
        }
    }
    crate::modules::model_manager::legacy_whisper_model_path()
}

fn has_native_whisper(dir: &Path) -> bool {
    find_named_file(dir, "whisper.dll").is_some()
}

fn find_named_file(dir: &Path, file_name: &str) -> Option<PathBuf> {
    let direct = dir.join(file_name);
    if direct.is_file() {
        return Some(direct);
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_named_file(&path, file_name) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|name| name == file_name) {
            return Some(path);
        }
    }

    None
}

fn sidecar_layout_valid(dir: &Path) -> bool {
    dir.join("WhisperSidecar.exe").is_file() && has_native_whisper(dir)
}

pub fn is_sidecar_installed() -> bool {
    find_valid_sidecar_dir().is_some()
}

pub fn is_sidecar_available(app: &AppHandle) -> bool {
    find_valid_sidecar_dir().is_some() || find_bundled_sidecar(Some(app)).is_some()
}

pub fn is_ready() -> bool {
    is_sidecar_installed() && whisper_model_path().is_some()
}

pub fn is_ready_for_app(app: &AppHandle) -> bool {
    is_sidecar_available(app) && whisper_model_path_for_app(app).is_some()
}

fn write_version_marker() -> Result<(), String> {
    if let Some(parent) = version_marker_path().parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(version_marker_path(), SIDECAR_VERSION).map_err(|e| e.to_string())
}

fn bundled_sidecar_dir_candidates(app: &AppHandle) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(path) = app.path().resolve(
        "resources/binaries/whisper-sidecar/win-x64",
        tauri::path::BaseDirectory::Resource,
    ) {
        candidates.push(path);
    }
    if let Ok(resource_dir) = app.path().resource_dir() {
        candidates.push(resource_dir.join("resources/binaries/whisper-sidecar/win-x64"));
        candidates.push(resource_dir.join("binaries/whisper-sidecar/win-x64"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("resources/binaries/whisper-sidecar/win-x64"));
            candidates.push(dir.join("whisper-sidecar/win-x64"));
        }
    }
    candidates.push(PathBuf::from(
        "apps/desktop/src-tauri/resources/binaries/whisper-sidecar/win-x64",
    ));
    candidates.push(PathBuf::from(
        "src-tauri/resources/binaries/whisper-sidecar/win-x64",
    ));
    candidates
}

fn collect_copy_jobs(
    src: &Path,
    dest: &Path,
    jobs: &mut Vec<(PathBuf, PathBuf, u64)>,
) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;

    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let dest_path = dest.join(entry.file_name());
        if path.is_dir() {
            collect_copy_jobs(&path, &dest_path, jobs)?;
        } else if path.is_file() {
            let size = path.metadata().map(|meta| meta.len()).unwrap_or(0);
            jobs.push((path, dest_path, size));
        }
    }

    Ok(())
}

fn copy_dir_with_progress(app: &AppHandle, src: &Path, dest: &Path) -> Result<(), String> {
    let mut jobs = Vec::new();
    collect_copy_jobs(src, dest, &mut jobs)?;
    let total: u64 = jobs.iter().map(|job| job.2).sum::<u64>().max(1);
    let mut copied = 0u64;
    let mut last_emitted = 0u8;

    crate::speech::download_events::emit_download_progress(app, "whisper_sidecar", 0, "downloading");

    for (src_path, dest_path, size) in jobs {
        if let Some(parent) = dest_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        if size > 4_000_000 {
            let mut input = fs::File::open(&src_path).map_err(|e| e.to_string())?;
            let mut output = fs::File::create(&dest_path).map_err(|e| e.to_string())?;
            let mut buffer = [0u8; 262_144];
            loop {
                let read = input.read(&mut buffer).map_err(|e| e.to_string())?;
                if read == 0 {
                    break;
                }
                output
                    .write_all(&buffer[..read])
                    .map_err(|e| e.to_string())?;
                copied += read as u64;
                let progress = ((copied as f64 / total as f64) * 100.0).floor() as u8;
                let progress = progress.min(99);
                if progress >= last_emitted.saturating_add(1) {
                    last_emitted = progress;
                    crate::speech::download_events::emit_download_progress(
                        app,
                        "whisper_sidecar",
                        progress,
                        "downloading",
                    );
                }
            }
            output.flush().map_err(|e| e.to_string())?;
        } else {
            fs::copy(&src_path, &dest_path).map_err(|e| e.to_string())?;
            copied += size;
            let progress = ((copied as f64 / total as f64) * 100.0).floor() as u8;
            let progress = progress.min(99);
            if progress >= last_emitted.saturating_add(1) {
                last_emitted = progress;
                crate::speech::download_events::emit_download_progress(
                    app,
                    "whisper_sidecar",
                    progress,
                    "downloading",
                );
            }
        }
    }

    crate::speech::download_events::emit_download_progress(app, "whisper_sidecar", 100, "complete");
    Ok(())
}

fn remove_stale_sidecar() -> Result<(), String> {
    let dir = sidecar_dir();
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn install_sidecar_from_dir(app: &AppHandle, src_dir: &Path) -> Result<(), String> {
    if !sidecar_layout_valid(src_dir) {
        return Err(format!(
            "Bundled WhisperSidecar layout is incomplete at {}",
            src_dir.display()
        ));
    }

    remove_stale_sidecar()?;
    copy_dir_with_progress(app, src_dir, &sidecar_dir())?;
    write_version_marker()?;
    stt_log::info(
        ENGINE,
        &format!("Installed WhisperSidecar bundle from {}", src_dir.display()),
    );
    Ok(())
}

pub fn ensure_whisper_model(app: &AppHandle) -> Result<Option<PathBuf>, String> {
    if let Some(path) = whisper_model_path_for_app(app) {
        return Ok(Some(path));
    }

    stt_log::info(ENGINE, "Whisper model missing — running model sync");
    let _ = crate::modules::model_manager::synchronize_models(app.clone());
    Ok(whisper_model_path_for_app(app))
}

pub async fn ensure_sidecar_installed(app: &AppHandle) -> Result<(), String> {
    if local_sidecar_ready() {
        return Ok(());
    }

    let bundled = find_bundled_sidecar(Some(app));
    if bundled.is_some() || find_valid_sidecar_dir().is_some() {
        if let Some(src_dir) = bundled {
            if !local_sidecar_ready() {
                match install_sidecar_from_dir(app, &src_dir) {
                    Ok(()) => {}
                    Err(error) => {
                        stt_log::warn(
                            ENGINE,
                            &format!(
                                "Using bundled WhisperSidecar; local copy failed: {error}"
                            ),
                        );
                    }
                }
            }
        }
        return Ok(());
    }

    Err("Whisper engine is missing from this install. Rebuild with pnpm build:whisper-sidecar, or install the full release.".into())
}

pub fn invalidate_server() {
    let mut guard = SERVER.lock();
    if let Some(mut server) = guard.take() {
        let _ = server.child.kill();
        let _ = server.child.wait();
        stt_log::info(ENGINE, "Stopped persistent WhisperSidecar");
    }
}

fn child_alive(child: &mut Child) -> bool {
    match child.try_wait() {
        Ok(None) => true,
        _ => false,
    }
}

fn start_server(model_path: &Path) -> Result<PersistentSidecar, String> {
    if !is_sidecar_installed() {
        return Err("WhisperSidecar not installed".into());
    }

    let workdir = active_sidecar_dir();
    let exe = sidecar_exe_in(&workdir);
    let mut command = configure_hidden_command(&exe, &workdir);
    command
        .stdin(Stdio::piped())
        .stderr(Stdio::inherit())
        .arg("--server")
        .arg("--model")
        .arg(model_path)
        .arg("--language")
        .arg("en");

    stt_log::info_fmt(
        ENGINE,
        format!("Starting persistent WhisperSidecar with {}", model_path.display()),
    );

    let mut child = command
        .spawn()
        .map_err(|e| format!("Failed to launch WhisperSidecar server: {e}"))?;
    let stdin = child
        .stdin
        .take()
        .ok_or("WhisperSidecar stdin not piped")?;
    let stdout = child
        .stdout
        .take()
        .ok_or("WhisperSidecar stdout not piped")?;
    let mut stdout = BufReader::new(stdout);

    let mut ready_line = String::new();
    stdout
        .read_line(&mut ready_line)
        .map_err(|e| format!("Failed to read WhisperSidecar handshake: {e}"))?;
    let ready: serde_json::Value = serde_json::from_str(ready_line.trim())
        .map_err(|e| format!("Invalid WhisperSidecar handshake: {e}"))?;
    if let Some(error) = ready.get("error").and_then(|v| v.as_str()) {
        let _ = child.kill();
        return Err(format!("WhisperSidecar server failed: {error}"));
    }
    if ready.get("ready").and_then(|v| v.as_bool()) != Some(true) {
        let _ = child.kill();
        return Err("WhisperSidecar server did not become ready".into());
    }

    Ok(PersistentSidecar {
        child,
        stdin,
        stdout,
        model_path: model_path.to_path_buf(),
    })
}

/// Starts (or restarts) the persistent server if it is missing, dead, or on another model.
fn ensure_server(
    guard: &mut Option<PersistentSidecar>,
    model_path: &Path,
) -> Result<(), String> {
    let restart = match guard.as_mut() {
        Some(server) => server.model_path != model_path || !child_alive(&mut server.child),
        None => true,
    };
    if restart {
        if let Some(mut server) = guard.take() {
            let _ = server.child.kill();
            let _ = server.child.wait();
        }
        *guard = Some(start_server(model_path)?);
    }
    Ok(())
}

/// Loads the model ahead of the first dictation so it doesn't pay the cold-start cost.
pub fn warm_server(app: &AppHandle) {
    let Some(model_path) = whisper_model_path_for_app(app) else {
        return;
    };
    match ensure_server(&mut SERVER.lock(), &model_path) {
        Ok(()) => stt_log::info(ENGINE, "Persistent WhisperSidecar warmed"),
        Err(e) => stt_log::warn(ENGINE, &format!("WhisperSidecar warm-up failed: {e}")),
    }
}

fn transcribe_via_server(
    model_path: &Path,
    wav_path: &Path,
    prompt: Option<&str>,
) -> Result<String, String> {
    let mut guard = SERVER.lock();
    ensure_server(&mut guard, model_path)?;

    let server = guard
        .as_mut()
        .ok_or("WhisperSidecar server is not running")?;
    let payload = serde_json::json!({
        "path": wav_path.to_string_lossy(),
        "prompt": prompt.unwrap_or(""),
    });
    writeln!(server.stdin, "{payload}").map_err(|e| format!("Failed to write Whisper request: {e}"))?;
    server
        .stdin
        .flush()
        .map_err(|e| format!("Failed to flush Whisper request: {e}"))?;

    let mut response = String::new();
    server
        .stdout
        .read_line(&mut response)
        .map_err(|e| format!("Failed to read Whisper response: {e}"))?;
    parse_sidecar_json(&response)
}

fn configure_hidden_command(exe: &Path, workdir: &Path) -> Command {
    let mut command = Command::new(exe);
    command
        .current_dir(workdir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    command
}

pub fn write_temp_wav(samples: &[f32], sample_rate: u32) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("voicegecko-whisper");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("clip_{}.wav", uuid::Uuid::new_v4()));

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&path, spec).map_err(|e| e.to_string())?;
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        writer.write_sample(v).map_err(|e| e.to_string())?;
    }
    writer.finalize().map_err(|e| e.to_string())?;
    Ok(path)
}

fn parse_sidecar_json(stdout: &str) -> Result<String, String> {
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return Err("Whisper sidecar returned empty output".into());
    }

    let value: serde_json::Value =
        serde_json::from_str(trimmed).map_err(|e| format!("Invalid sidecar JSON: {e}"))?;

    if let Some(error) = value.get("error").and_then(|v| v.as_str()) {
        return Err(format!("Whisper sidecar error: {error}"));
    }

    value
        .get("text")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Whisper sidecar returned empty transcript".into())
}

pub fn transcribe_wav_file(
    model_path: &Path,
    wav_path: &Path,
    prompt: Option<&str>,
) -> Result<String, String> {
    if !is_sidecar_installed() {
        return Err("WhisperSidecar not installed".into());
    }

    let workdir = active_sidecar_dir();
    let exe = sidecar_exe_in(&workdir);
    stt_log::info_fmt(
        ENGINE,
        format!(
            "Transcribing {} with model {}",
            wav_path.display(),
            model_path.display()
        ),
    );

    let mut command = configure_hidden_command(&exe, &workdir);
    command
        .arg("--model")
        .arg(model_path)
        .arg("--input")
        .arg(wav_path)
        .arg("--language")
        .arg("en");

    if let Some(hint) = prompt.filter(|p| !p.trim().is_empty()) {
        command.arg("--prompt").arg(hint);
        stt_log::debug(ENGINE, &format!("Whisper prompt: {}", summarize_text(hint, 120)));
    }

    let output = command
        .output()
        .map_err(|e| format!("Failed to launch WhisperSidecar: {e}"))?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        stt_log::debug(ENGINE, &stderr);
    }

    if !output.status.success() {
        return Err(format!(
            "WhisperSidecar failed (status {:?}): {}",
            output.status.code(),
            stderr.trim()
        ));
    }

    parse_sidecar_json(&String::from_utf8_lossy(&output.stdout))
}

pub fn transcribe_samples(
    app: &AppHandle,
    samples: &[f32],
    sample_rate: u32,
    prompt: Option<&str>,
) -> Result<String, String> {
    let _gpu = super::nemotron::reserve_for_whisper();
    let model_path = whisper_model_path_for_app(app).ok_or("Whisper ggml model not found")?;
    let wav = write_temp_wav(samples, sample_rate)?;
    let result = transcribe_via_server(&model_path, &wav, prompt).or_else(|err| {
        stt_log::warn(ENGINE, &format!("Persistent sidecar failed, retrying one-shot: {err}"));
        invalidate_server();
        transcribe_wav_file(&model_path, &wav, prompt)
    });
    let _ = fs::remove_file(&wav);
    result.map(|text| collapse_repeated_sentences(&text))
}

/// Whisper sometimes gets stuck and emits the same sentence over and over.
/// Drop any sentence that repeats the one immediately before it.
pub fn collapse_repeated_sentences(text: &str) -> String {
    fn norm(s: &str) -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace())
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }
    let mut out: Vec<&str> = Vec::new();
    let mut last = String::new();
    let mut start = 0;
    let bytes: Vec<(usize, char)> = text.char_indices().collect();
    for (i, &(idx, c)) in bytes.iter().enumerate() {
        let next_is_space = bytes.get(i + 1).map_or(true, |&(_, n)| n.is_whitespace());
        if matches!(c, '.' | '?' | '!') && next_is_space {
            let end = idx + c.len_utf8();
            let piece = &text[start..end];
            let key = norm(piece);
            if key.is_empty() || key != last {
                out.push(piece.trim());
            }
            if !key.is_empty() {
                last = key;
            }
            start = end;
        }
    }
    let tail = text[start..].trim();
    if !tail.is_empty() && norm(tail) != last {
        out.push(tail);
    }
    out.retain(|p| !p.is_empty());
    out.join(" ")
}

#[cfg(test)]
mod repeat_tests {
    use super::collapse_repeated_sentences as c;
    #[test]
    fn collapses_loops() {
        assert_eq!(
            c("a bit of a... I'll send you a few. I'll send you a few. I'll send you a few. Done!"),
            "a bit of a... I'll send you a few. Done!"
        );
        assert_eq!(c("Yes. No. Yes."), "Yes. No. Yes.");
        assert_eq!(c("Hello there"), "Hello there");
        assert_eq!(c("Go. Go. go"), "Go.");
    }
}

fn summarize_text(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    trimmed.chars().take(max_chars).collect::<String>() + "…"
}

pub fn compare_ready_models_on_samples(
    app: &AppHandle,
    samples: &[f32],
    sample_rate: u32,
) -> Result<crate::dictation::types::WhisperModelCompareResponse, String> {
    score_models_on_samples(app, samples, sample_rate, &[])
}

pub fn score_models_on_samples(
    app: &AppHandle,
    samples: &[f32],
    sample_rate: u32,
    model_ids: &[String],
) -> Result<crate::dictation::types::WhisperModelCompareResponse, String> {
    use crate::dictation::types::{WhisperAccuracyProgress, WhisperModelCompareResult};
    use crate::modules::model_manager::{self, ModelStatus};
    use std::time::Instant;

    if samples.is_empty() {
        return Err("Audio samples are empty".into());
    }
    static SCORING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _scoring = SCORING.try_lock().map_err(|_| "A model comparison is already running")?;

    enum Backend {
        Whisper(PathBuf),
        Local,
    }

    let selected_id =
        model_manager::get_gpu_whisper_model_id(app.clone()).map_err(|error| error.to_string())?;
    let nemotron_selected = super::nemotron::selected(app) == crate::dictation::types::EngineId::NemotronNvfp4;
    let mut targets = Vec::new();
    if is_sidecar_installed() {
        let catalog = model_manager::list_gpu_whisper_models(app.clone()).map_err(|error| error.to_string())?;
        targets.extend(catalog.into_iter().filter_map(|entry| {
            if entry.status != ModelStatus::Downloaded
                || (!model_ids.is_empty() && !model_ids.contains(&entry.id)) {
                return None;
            }
            let path = model_manager::model_file_path(app, &entry.id)?;
            Some((entry.id, entry.name, Backend::Whisper(path)))
        }));
    }
    targets.extend(super::model_lab::list_comparison_models(app.clone()).into_iter()
        .filter(|model| model.ready && model_ids.iter().any(|id| id == model.id))
        .map(|model| (model.id.to_string(), model.name.to_string(), Backend::Local)));
    if targets.is_empty() {
        return Err("Select an installed model to compare".into());
    }

    let wav = write_temp_wav(samples, sample_rate)?;
    let total = targets.len();
    let mut results = Vec::with_capacity(total);
    let _gpu = super::nemotron::reserve_for_whisper();
    invalidate_server();
    for (index, (id, name, backend)) in targets.into_iter().enumerate() {
        let _ = app.emit(
            "whisper-accuracy-progress",
            WhisperAccuracyProgress {
                index: index + 1,
                total,
                model_id: id.clone(),
                model_name: name.clone(),
            },
        );

        let output = match backend {
            Backend::Whisper(path) => {
                let load_and_first = Instant::now();
                // This comparison uses default prompts for each model.
                let result = transcribe_via_server(&path, &wav, None).and_then(|_| {
                    let warm = Instant::now();
                    let cold_ms = load_and_first.elapsed().as_millis() as u64;
                    let text = transcribe_via_server(&path, &wav, None)?;
                    Ok((text, warm.elapsed().as_millis() as u64, cold_ms, false))
                });
                invalidate_server();
                result
            }
            Backend::Local => super::model_lab::score(app, &id, &wav).map(|result| {
                (
                    result.text,
                    result.latency_ms,
                    result.ready_ms + result.first_inference_ms,
                    result.draft_model.is_some(),
                )
            }),
        };
        let selected = if nemotron_selected { id == super::model_lab::NVFP4_ID } else { id == selected_id };
        let result = match output {
            Ok((text, latency_ms, cold_ms, used_draft)) => WhisperModelCompareResult {
                model_id: id,
                model_name: if used_draft { format!("{name} + DFlash2") } else { name },
                text_snippet: summarize_text(&text, 160),
                text,
                latency_ms,
                cold_ms: Some(cold_ms),
                available: true,
                selected,
            },
            Err(error) => WhisperModelCompareResult {
                model_id: id,
                model_name: name,
                text: String::new(),
                text_snippet: summarize_text(&error, 160),
                latency_ms: 0,
                cold_ms: None,
                available: false,
                selected,
            },
        };
        results.push(result);
    }
    let _ = fs::remove_file(&wav);

    Ok(crate::dictation::types::WhisperModelCompareResponse {
        sample_id: "last_dictation".into(),
        sample_label: format!(
            "Last dictation ({:.1}s @ {} Hz)",
            samples.len() as f64 / sample_rate as f64,
            sample_rate
        ),
        results,
    })
}
