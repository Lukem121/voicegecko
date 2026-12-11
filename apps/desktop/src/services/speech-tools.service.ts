import { invoke } from '@tauri-apps/api/core';

export type SpeechStyle =
  | 'standard'
  | 'verbatim'
  | 'readable'
  | 'technical'
  | 'spoken_numbers';

export type SpeechPreferences = {
  language: string;
  style: SpeechStyle;
  useDictionary: boolean;
  livePreview: boolean;
  fastFinish: boolean;
};

export type SpeechLanguage = { code: string; name: string };

export type SpeechTools = {
  preferences: SpeechPreferences;
  languages: SpeechLanguage[];
  liveReady: boolean;
  liveRuntime: boolean;
  hasRecording: boolean;
  models: Array<{ id: string; name: string; ready: boolean }>;
};

type SpeechRequestBase = {
  source: 'last_recording' | 'file';
  model: string;
  language: string;
  style: SpeechStyle;
  dictionary: boolean;
  hints: string;
};

export type SpeechRequest = SpeechRequestBase &
  (
    | { task: 'transcribe'; timestamps: boolean; speakers: boolean; instructions: string }
    | { task: 'translate'; target: string }
    | { task: 'ask'; question: string }
  );

export type TimedWord = {
  index: number;
  word: string;
  start: number;
  end: number;
  speaker: string | null;
};

export type SpeechResult = {
  source: string;
  text: string;
  words: TimedWord[];
  vtt: string | null;
  alignment: string | null;
};

export const speechToolsKey = ['speech-tools'] as const;
export const getSpeechTools = () => invoke<SpeechTools>('get_speech_tools');
export const downloadLivePreviewModel = () => invoke<void>('download_live_preview_model');
export const saveSpeechPreferences = (preferences: SpeechPreferences) =>
  invoke<SpeechPreferences>('save_speech_settings', { preferences });
export const analyzeSpeech = (request: SpeechRequest) =>
  invoke<SpeechResult | null>('analyze_speech', { request });
export const saveSpeechExport = (format: 'text' | 'json' | 'vtt', contents: string) =>
  invoke<boolean>('save_speech_export', { format, contents });
