use serde::{Deserialize, Serialize};
use std::{path::Path, path::PathBuf, process::Command};
use tauri::{AppHandle, Manager};

const NEMOTRON: &str = "NVIDIA-Nemotron-3.5-Transcribe-30B-A4B";
const NEMO_EXE: &str = "nemo-speech-0.3.1-windows-x86_64-cuda/bin/nemo-speech.exe";
const RUNNER: &str = "resources/model-lab/run_asr.py";
const DRAFT_MODEL: &str = "nemotron/NVIDIA-Nemotron-3.5-Transcribe-30B-A4B-DFlash2-BF16.gguf";
pub const NVFP4_ID: &str = "nemotron-nvfp4";
pub const IQ4_ID: &str = "nemotron-iq4-nl";
pub const NVFP4_NAME: &str = "Nemotron 3.5 Transcribe · NVFP4";

const MODELS: [(&str, &str); 3] = [
    ("qwen3-asr-1.7b", "Qwen3-ASR 1.7B"),
    (IQ4_ID, "Nemotron 3.5 Transcribe · IQ4_NL"),
    (NVFP4_ID, NVFP4_NAME),
];

#[derive(Serialize)]
pub struct ComparisonModel {
    pub id: &'static str,
    pub name: &'static str,
    pub ready: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonOutput {
    pub text: String,
    pub latency_ms: u64,
    pub ready_ms: u64,
    pub first_inference_ms: u64,
    pub draft_model: Option<String>,
}

pub fn model_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .local_data_dir()
        .map(|path| path.join("VoiceGecko").join("model-lab"))
        .map_err(|error| error.to_string())
}

pub fn nemo_executable(root: &Path) -> PathBuf {
    root.join(NEMO_EXE)
}

pub struct NemotronFiles {
    pub executable: PathBuf,
    pub decoder: PathBuf,
    pub encoder: PathBuf,
    pub draft: Option<PathBuf>,
}

pub fn nemotron_files(root: &Path, id: &str, use_draft: bool) -> Option<NemotronFiles> {
    let (variant, bytes) = match id {
        IQ4_ID => ("IQ4_NL", 20_352_805_856),
        NVFP4_ID => ("NVFP4", 22_765_076_480),
        _ => return None,
    };
    let decoder = format!("nemotron/{NEMOTRON}-{variant}.gguf");
    let encoder = format!("nemotron/{NEMOTRON}-Encoder-F16.gguf");
    let executable = nemo_executable(root);
    if !executable.is_file()
        || !complete(root, &decoder, bytes)
        || !complete(root, &encoder, 1_670_410_080)
    {
        return None;
    }
    Some(NemotronFiles {
        executable,
        decoder: root.join(decoder),
        encoder: root.join(encoder),
        draft: if use_draft { draft_model(root) } else { None },
    })
}

fn runner_path(app: &AppHandle) -> PathBuf {
    let resource = app
        .path()
        .resource_dir()
        .map(|path| path.join(RUNNER))
        .unwrap_or_default();
    if cfg!(debug_assertions) && !resource.is_file() {
        return Path::new(env!("CARGO_MANIFEST_DIR")).join(RUNNER);
    }
    resource
}

fn complete(root: &Path, relative: &str, bytes: u64) -> bool {
    root.join(relative)
        .metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.len() == bytes)
}

fn python(root: &Path) -> PathBuf {
    root.join("qwen-runtime/Scripts/python.exe")
}

#[tauri::command]
pub fn list_comparison_models(app: AppHandle) -> Vec<ComparisonModel> {
    let Ok(root) = model_root(&app) else {
        return Vec::new();
    };
    if !cfg!(target_os = "windows") {
        return Vec::new();
    }
    let runtime_ready = python(&root).is_file() && runner_path(&app).is_file();
    MODELS
        .iter()
        .map(|&(id, name)| {
            let ready = match id {
                "qwen3-asr-1.7b" => {
                    runtime_ready
                        && root
                            .join("qwen-runtime/Lib/site-packages/qwen_asr")
                            .is_dir()
                        && root.join("qwen/config.json").is_file()
                        && complete(
                            &root,
                            "qwen/model-00001-of-00002.safetensors",
                            4_220_320_824,
                        )
                        && complete(&root, "qwen/model-00002-of-00002.safetensors", 478_200_688)
                }
                _ => nemotron_files(&root, id, false).is_some(),
            };
            ComparisonModel { id, name, ready }
        })
        .collect()
}

pub fn score(app: &AppHandle, id: &str, wav: &Path) -> Result<ComparisonOutput, String> {
    if id == NVFP4_ID {
        match run_comparison(app, id, wav, true) {
            Ok(result) => return Ok(result),
            Err(error) if draft_model(&model_root(app)?).is_some() => {
                log::warn!("Nemotron DFlash2 failed, retrying with built-in decoding: {error}")
            }
            Err(error) => return Err(error),
        }
    }
    run_comparison(app, id, wav, false)
}

pub fn nvfp4_ready(app: &AppHandle) -> bool {
    comparison_ready(app, NVFP4_ID)
}

pub fn comparison_ready(app: &AppHandle, id: &str) -> bool {
    list_comparison_models(app.clone())
        .iter()
        .any(|model| model.id == id && model.ready)
}

fn draft_model(root: &Path) -> Option<PathBuf> {
    complete(root, DRAFT_MODEL, 1_149_497_536).then(|| root.join(DRAFT_MODEL))
}

pub fn runtime_command(
    app: &AppHandle,
    id: &str,
    use_draft: bool,
) -> Result<(Command, bool), String> {
    let root = model_root(app)?;
    let mut command = Command::new(python(&root));
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
        .arg(runner_path(app))
        .arg(id)
        .arg("--model-root")
        .arg(&root);
    let draft = if use_draft { draft_model(&root) } else { None };
    if let Some(draft_model) = &draft {
        command.arg("--draft-model").arg(draft_model);
    }
    Ok((command, draft.is_some()))
}

fn run_comparison(
    app: &AppHandle,
    id: &str,
    wav: &Path,
    use_draft: bool,
) -> Result<ComparisonOutput, String> {
    let (mut command, _) = runtime_command(app, id, use_draft)?;
    let output = command
        .arg("--wav")
        .arg(wav)
        .output()
        .map_err(|error| format!("Could not start the local speech runtime: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.lines().last().unwrap_or("No runtime error details");
        return Err(format!("{id}: {detail}"));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("Could not read the local speech runtime response: {error}"))
}
