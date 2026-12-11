use super::model_lab::{self, IQ4_ID, NVFP4_ID};
use super::{live_preview, nemotron, whisper_sidecar};
use crate::dictation::session::DictationSessionManager;
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Arc};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_store::StoreExt;

const STORE: &str = "speech-tools.json";
const SETTINGS: &str = "preferences";
const AUDIO_EXTENSIONS: &[&str] = &["wav", "flac", "mp3"];

#[derive(Clone, Copy, Serialize)]
pub struct Language {
    code: &'static str,
    name: &'static str,
}

const LANGUAGES: &[Language] = &[
    Language {
        code: "ar",
        name: "Arabic",
    },
    Language {
        code: "bn",
        name: "Bengali",
    },
    Language {
        code: "zh",
        name: "Chinese",
    },
    Language {
        code: "cs",
        name: "Czech",
    },
    Language {
        code: "da",
        name: "Danish",
    },
    Language {
        code: "nl",
        name: "Dutch",
    },
    Language {
        code: "en",
        name: "English",
    },
    Language {
        code: "fi",
        name: "Finnish",
    },
    Language {
        code: "fr",
        name: "French",
    },
    Language {
        code: "de",
        name: "German",
    },
    Language {
        code: "el",
        name: "Greek",
    },
    Language {
        code: "he",
        name: "Hebrew",
    },
    Language {
        code: "hi",
        name: "Hindi",
    },
    Language {
        code: "hu",
        name: "Hungarian",
    },
    Language {
        code: "id",
        name: "Indonesian",
    },
    Language {
        code: "it",
        name: "Italian",
    },
    Language {
        code: "ja",
        name: "Japanese",
    },
    Language {
        code: "ko",
        name: "Korean",
    },
    Language {
        code: "ms",
        name: "Malay",
    },
    Language {
        code: "no",
        name: "Norwegian",
    },
    Language {
        code: "fa",
        name: "Persian",
    },
    Language {
        code: "pl",
        name: "Polish",
    },
    Language {
        code: "pt",
        name: "Portuguese",
    },
    Language {
        code: "ro",
        name: "Romanian",
    },
    Language {
        code: "ru",
        name: "Russian",
    },
    Language {
        code: "es",
        name: "Spanish",
    },
    Language {
        code: "sv",
        name: "Swedish",
    },
    Language {
        code: "tl",
        name: "Tagalog",
    },
    Language {
        code: "ta",
        name: "Tamil",
    },
    Language {
        code: "th",
        name: "Thai",
    },
    Language {
        code: "tr",
        name: "Turkish",
    },
    Language {
        code: "uk",
        name: "Ukrainian",
    },
    Language {
        code: "vi",
        name: "Vietnamese",
    },
];

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechStyle {
    #[default]
    Standard,
    Verbatim,
    Readable,
    Technical,
    SpokenNumbers,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SpeechSettings {
    pub language: String,
    pub style: SpeechStyle,
    pub use_dictionary: bool,
    pub live_preview: bool,
    pub fast_finish: bool,
}

impl Default for SpeechSettings {
    fn default() -> Self {
        Self {
            language: "en".into(),
            style: SpeechStyle::Standard,
            use_dictionary: false,
            live_preview: false,
            fast_finish: false,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechTools {
    preferences: SpeechSettings,
    languages: &'static [Language],
    live_ready: bool,
    live_runtime: bool,
    has_recording: bool,
    models: Vec<model_lab::ComparisonModel>,
}

#[derive(Serialize)]
pub struct SpeechOptions {
    pub(super) language: Option<String>,
    pub(super) instruction: Option<String>,
    pub(super) timestamps: bool,
    pub(super) speakers: bool,
}

#[derive(Deserialize, Serialize)]
pub struct TimedWord {
    #[serde(rename(deserialize = "word_index"))]
    index: usize,
    word: String,
    start: f64,
    end: f64,
    speaker: Option<String>,
}

#[derive(Serialize)]
pub struct SpeechOutput {
    pub text: String,
    pub words: Vec<TimedWord>,
    pub vtt: Option<String>,
    pub alignment: Option<String>,
}

#[derive(Serialize)]
pub struct SpeechAnalysis {
    source: String,
    #[serde(flatten)]
    output: SpeechOutput,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechSource {
    LastRecording,
    File,
}

#[derive(Deserialize)]
#[serde(tag = "task", rename_all = "snake_case")]
enum SpeechTask {
    Transcribe {
        timestamps: bool,
        speakers: bool,
        instructions: Option<String>,
    },
    Translate {
        target: String,
    },
    Ask {
        question: String,
    },
}

#[derive(Deserialize)]
pub struct SpeechAnalysisRequest {
    source: SpeechSource,
    model: String,
    language: String,
    style: SpeechStyle,
    dictionary: bool,
    hints: String,
    #[serde(flatten)]
    task: SpeechTask,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechExport {
    Text,
    Vtt,
    Json,
}

pub fn settings(app: &AppHandle) -> SpeechSettings {
    app.store(STORE)
        .ok()
        .and_then(|store| store.get(SETTINGS))
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub fn get_speech_tools(app: AppHandle) -> SpeechTools {
    let models = model_lab::list_comparison_models(app.clone())
        .into_iter()
        .filter(|model| matches!(model.id, NVFP4_ID | IQ4_ID))
        .collect();
    let has_recording = app
        .state::<Arc<DictationSessionManager>>()
        .last_compare_clip()
        .is_ok();
    SpeechTools {
        preferences: settings(&app),
        languages: LANGUAGES,
        live_ready: live_preview::available(&app),
        live_runtime: live_preview::runtime_available(&app),
        has_recording,
        models,
    }
}

#[tauri::command]
pub fn save_speech_settings(
    app: AppHandle,
    preferences: SpeechSettings,
) -> Result<SpeechSettings, String> {
    language(&preferences.language)?;
    let store = app.store(STORE).map_err(|error| error.to_string())?;
    let saved = serde_json::to_value(&preferences).map_err(|error| error.to_string())?;
    store.set(SETTINGS, saved);
    store.save().map_err(|error| error.to_string())?;
    live_preview::prewarm(&app);
    Ok(preferences)
}

fn language(code: &str) -> Result<Option<Language>, String> {
    if code == "auto" {
        return Ok(None);
    }
    LANGUAGES
        .iter()
        .copied()
        .find(|language| language.code == code)
        .map(Some)
        .ok_or_else(|| "Choose a supported language.".into())
}

fn vocabulary(app: &AppHandle, use_dictionary: bool, hints: &str) -> Vec<String> {
    let dictionary = use_dictionary
        .then(|| {
            crate::db::open_db(app)
                .ok()
                .and_then(|db| crate::db::recent_dictionary_words(&db, 24).ok())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let mut terms = Vec::<String>::new();
    for term in hints
        .split([',', '\n'])
        .chain(dictionary.iter().map(String::as_str))
    {
        let term = term.trim();
        if !term.is_empty()
            && term.chars().count() <= 80
            && !term.contains("<|")
            && !term.chars().any(char::is_control)
            && !terms
                .iter()
                .any(|previous| previous.eq_ignore_ascii_case(term))
        {
            terms.push(term.to_owned());
            if terms.len() == 12 {
                break;
            }
        }
    }
    terms
}

fn transcription_options(
    style: SpeechStyle,
    lang: Option<Language>,
    terms: Vec<String>,
    timestamps: bool,
    speakers: bool,
) -> SpeechOptions {
    let instruction = if !matches!(style, SpeechStyle::Standard) || !terms.is_empty() || speakers {
        let wording = match style {
            SpeechStyle::Standard | SpeechStyle::Verbatim => "Transcribe with punctuation and capitalization. Include all spoken words, fillers and repetitions.",
            SpeechStyle::Readable => "Transcribe with punctuation and capitalization. Omit fillers and accidental repetitions. Keep the other spoken wording unchanged.",
            SpeechStyle::Technical => "Transcribe with punctuation and capitalization. Preserve exact values and separators in emails, URLs, file paths, commands and identifiers. Use their conventional written forms.",
            SpeechStyle::SpokenNumbers => "Transcribe word for word without punctuation. Write numbers as spoken words and keep individually spoken letters separate.",
        };
        let mut prompt =
            format!("{wording} Keep the original spoken language and return only the transcript.");
        if let Some(language) = lang {
            prompt.push_str(&format!(" The speech is in {}.", language.name));
        }
        if speakers {
            prompt.push_str(" Start each speaker turn with a tag such as <spk:0> or <spk:1> and keep each speaker's tag consistent. Up to eight speakers can be labeled.");
        }
        if !terms.is_empty() {
            prompt.push_str(&format!(
                " Context terms: {}. Use these spellings only when supported by the audio.",
                terms.join(", ")
            ));
        }
        Some(prompt)
    } else {
        None
    };
    SpeechOptions {
        language: lang.map(|value| value.code.to_owned()),
        instruction,
        timestamps: timestamps || speakers,
        speakers,
    }
}

pub fn uses_model_formatting(app: &AppHandle) -> bool {
    !matches!(settings(app).style, SpeechStyle::Standard)
}

pub fn dictation_options(app: &AppHandle) -> Option<SpeechOptions> {
    let prefs = settings(app);
    let lang = language(&prefs.language).unwrap_or(None);
    let terms = vocabulary(app, prefs.use_dictionary, "");
    if prefs.language == "en" && matches!(prefs.style, SpeechStyle::Standard) && terms.is_empty() {
        return None;
    }
    Some(transcription_options(
        prefs.style,
        lang,
        terms,
        false,
        false,
    ))
}

#[tauri::command]
pub async fn analyze_speech(
    app: AppHandle,
    request: SpeechAnalysisRequest,
) -> Result<Option<SpeechAnalysis>, String> {
    let model = match request.model.as_str() {
        NVFP4_ID => NVFP4_ID,
        IQ4_ID => IQ4_ID,
        _ => return Err("Choose a Nemotron transcription model.".into()),
    };
    if !model_lab::comparison_ready(&app, model) {
        return Err("Install the selected model to analyze audio.".into());
    }
    let lang = language(&request.language)?;
    let language_code = lang.map(|value| value.code.to_owned());
    let spoken_language = lang
        .map(|value| format!(" The speech is in {}.", value.name))
        .unwrap_or_default();
    let (options, speakers) = match request.task {
        SpeechTask::Transcribe {
            timestamps,
            speakers,
            instructions,
        } => {
            let mut options = transcription_options(
                request.style,
                lang,
                vocabulary(&app, request.dictionary, &request.hints),
                timestamps,
                speakers,
            );
            if let Some(custom) = instructions
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
            {
                if custom.chars().count() > 500 || custom.contains("<|") {
                    return Err("Use up to 500 characters of formatting instructions without special tokens.".into());
                }
                let prompt = options.instruction.get_or_insert_with(|| {
                    format!(
                        "Transcribe accurately and output only the transcript.{spoken_language}"
                    )
                });
                prompt.push_str(&format!(" Formatting instructions: {custom}"));
            }
            (options, speakers)
        }
        SpeechTask::Translate { target } => {
            let target = language(&target)?.ok_or("Choose a translation language.")?;
            (SpeechOptions {
                language: language_code, timestamps: false, speakers: false,
                instruction: Some(format!("Translate the speech into {}. Output only the translation.{spoken_language}", target.name)),
            }, false)
        }
        SpeechTask::Ask { question } => {
            let question = question.trim();
            if question.is_empty() || question.chars().count() > 500 || question.contains("<|") {
                return Err(
                    "Enter a question of 1 to 500 characters without special tokens.".into(),
                );
            }
            (SpeechOptions {
                language: language_code, timestamps: false, speakers: false,
                instruction: Some(format!("Answer in English using only information supported by the audio. If the audio does not answer the question, say so.{spoken_language} Question: {question}")),
            }, false)
        }
    };

    tauri::async_runtime::spawn_blocking(move || {
        let (audio, temporary, source) = match request.source {
            SpeechSource::LastRecording => {
                let clip = app
                    .state::<Arc<DictationSessionManager>>()
                    .last_compare_clip()?;
                let audio = whisper_sidecar::write_temp_wav(&clip.samples, clip.sample_rate)?;
                (audio, true, "Last recording".to_owned())
            }
            SpeechSource::File => {
                let Some(file) = app
                    .dialog()
                    .file()
                    .set_title("Choose a recording")
                    .add_filter("Audio", AUDIO_EXTENSIONS)
                    .blocking_pick_file()
                else {
                    return Ok(None);
                };
                let path = file.into_path().map_err(|error| error.to_string())?;
                let extension = path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let metadata = path
                    .metadata()
                    .map_err(|error| format!("Could not open the recording: {error}"))?;
                if !AUDIO_EXTENSIONS.contains(&extension.as_str()) || !metadata.is_file() {
                    return Err("Choose a WAV, FLAC or MP3 recording.".into());
                }
                if metadata.len() > 180 * 1024 * 1024 {
                    return Err(
                        "Choose an audio file under 180 MiB or export it as compressed FLAC."
                            .into(),
                    );
                }
                let source = path
                    .file_name()
                    .ok_or("Audio file is missing its name")?
                    .to_string_lossy()
                    .into_owned();
                (path, false, source)
            }
        };
        let output = nemotron::transcribe(&app, model, Path::new(&audio), Some(&options));
        if temporary {
            let _ = std::fs::remove_file(audio);
        }
        let mut output = output?;
        if !speakers {
            for word in &mut output.words {
                word.speaker = None;
            }
        }
        Ok(Some(SpeechAnalysis { source, output }))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn save_speech_export(
    app: AppHandle,
    format: SpeechExport,
    contents: String,
) -> Result<bool, String> {
    let (label, extension) = match format {
        SpeechExport::Text => ("Plain text", "txt"),
        SpeechExport::Vtt => ("WebVTT subtitles", "vtt"),
        SpeechExport::Json => ("JSON transcript", "json"),
    };
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Save speech result")
            .set_file_name(format!("VoiceGecko transcript.{extension}"))
            .add_filter(label, &[extension])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let path = file.into_path().map_err(|error| error.to_string())?;
        std::fs::write(path, contents)
            .map_err(|error| format!("Could not save the export: {error}"))?;
        Ok(true)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::{language, transcription_options, SpeechStyle};

    #[test]
    fn short_vocabulary_and_speakers_make_a_local_prompt() {
        let options = transcription_options(
            SpeechStyle::Technical,
            language("en").unwrap(),
            vec!["VoiceGecko".into()],
            false,
            true,
        );
        assert!(options.timestamps);
        assert!(options.speakers);
        let instruction = options.instruction.unwrap();
        assert!(instruction.contains("Context terms: VoiceGecko"));
        assert!(instruction.contains("only when supported by the audio"));
        assert!(instruction.contains("<spk:0>"));
    }

    #[test]
    fn automatic_language_leaves_the_model_to_infer_it() {
        let options = transcription_options(
            SpeechStyle::Standard,
            language("auto").unwrap(),
            vec![],
            false,
            false,
        );
        assert!(options.language.is_none() && options.instruction.is_none());
    }
}
