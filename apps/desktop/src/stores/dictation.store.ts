import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { create } from 'zustand';
import { devtools } from 'zustand/middleware';
import type {
  DictationEvent,
  EngineId,
  InteractionModeId,
  SessionStatus,
  StartSessionRequest,
} from '~/types/dictation-events';
import { DICTATION_EVENT_CHANNEL } from '~/types/dictation-events';

type DictationStoreState = {
  session: SessionStatus | null;
  partialText: string;
  activeSessionId: string | null;
  livePreviewError: string | null;
  finalText: string;
  formattedText: string;
  phase: string;
  error: string | null;
  lastEngineId: string | null;
  lastLatencyMs: number | null;
  lastTranscript: string | null;
  lastAccuracy: {
    percent: number;
    latencyMs: number | null;
    profileLabel: string;
  } | null;
  outputTarget: string | null;
  confirmText: string | null;

  startSession: (request: StartSessionRequest) => Promise<SessionStatus>;
  cancelSession: () => Promise<void>;
  handleEvent: (event: DictationEvent) => void;
  clearConfirmText: () => void;
  confirmPaste: (text: string) => Promise<void>;
  setLastAccuracy: (result: {
    percent: number;
    latencyMs: number | null;
    profileLabel: string;
  }) => void;
  reset: () => void;
};

export const useDictationStore = create<DictationStoreState>()(
  devtools(
    (set, get) => ({
      session: null,
      partialText: '',
      activeSessionId: null,
      livePreviewError: null,
      finalText: '',
      formattedText: '',
      phase: 'idle',
      error: null,
      lastEngineId: null,
      lastLatencyMs: null,
      lastTranscript: null,
      lastAccuracy: null,
      outputTarget: null,
      confirmText: null,

      startSession: async (request) => {
        const status = await invoke<SessionStatus>('start_dictation_session', {
          request,
        });
        set({
          session: status,
          phase: status.phase,
          partialText: '',
          finalText: '',
          formattedText: '',
          error: null,
          lastEngineId: status.engineId,
        });
        return status;
      },

      cancelSession: async () => {
        await invoke('cancel_dictation_session');
        get().reset();
      },

      handleEvent: (event) => {
        switch (event.type) {
          case 'sessionStarted':
            set({
              activeSessionId: event.sessionId,
              phase: 'recording',
              lastEngineId: event.engineId,
              outputTarget: event.outputTarget,
              confirmText: null,
              partialText: '',
              livePreviewError: null,
              finalText: '',
              formattedText: '',
              lastTranscript: null,
            });
            break;
          case 'partialTranscript':
            if (get().activeSessionId === event.sessionId && get().phase === 'recording') {
              set({ partialText: event.text });
            }
            break;
          case 'livePreviewError':
            if (get().activeSessionId === event.sessionId && get().phase === 'recording') {
              set({ livePreviewError: event.message });
            }
            break;
          case 'finalTranscript':
            set({
              partialText: '',
              finalText: event.text,
              lastEngineId: event.engineId,
              lastLatencyMs: event.latencyMs,
              lastTranscript: event.text,
              phase: 'transcribing',
            });
            break;
          case 'formattedText':
            set({ formattedText: event.text, phase: 'formatting' });
            break;
          case 'sessionComplete': {
            const needsConfirm = get().outputTarget === 'box_confirm_paste';
            set({
              partialText: '',
              activeSessionId: null,
              finalText: '',
              formattedText: '',
              phase: needsConfirm ? 'confirm' : 'done',
              confirmText: needsConfirm ? event.text : null,
              session: needsConfirm ? get().session : null,
            });
            if (!needsConfirm) {
              set({ session: null, outputTarget: null });
            }
            break;
          }
          case 'sessionError':
            set({
              error: event.message,
              phase: 'error',
              session: null,
              partialText: '',
              activeSessionId: null,
              finalText: '',
              formattedText: '',
            });
            break;
          case 'phaseChanged':
            set({ phase: event.phase });
            break;
          default:
            break;
        }
      },

      clearConfirmText: () => {
        set({ confirmText: null, phase: 'idle', outputTarget: null, session: null });
      },

      confirmPaste: async (text: string) => {
        const session = get().session;
        if (!session) {
          return;
        }
        await invoke('confirm_dictation_paste', {
          sessionId: session.sessionId,
          text,
        });
        set({ confirmText: null, phase: 'done', session: null, outputTarget: null });
      },

      setLastAccuracy: (result) => {
        set({ lastAccuracy: result });
      },

      reset: () => {
        set({
          session: null,
          partialText: '',
          activeSessionId: null,
          livePreviewError: null,
          finalText: '',
          formattedText: '',
          phase: 'idle',
          error: null,
          outputTarget: null,
          confirmText: null,
        });
      },
    }),
    { name: 'dictation-store' }
  )
);

let dictationListenerInitialized = false;

export async function initializeDictationEvents(): Promise<void> {
  if (dictationListenerInitialized) {
    return;
  }
  dictationListenerInitialized = true;

  await listen<DictationEvent>(DICTATION_EVENT_CHANNEL, (event) => {
    useDictationStore.getState().handleEvent(event.payload);
  });
}

export async function listEngines(): Promise<
  Array<[string, string, boolean]>
> {
  return invoke('list_dictation_engines');
}

export function modeForShortcutId(shortcutId: string): InteractionModeId {
  switch (shortcutId) {
    case 'push-to-talk':
      return 'ptt_batch';
    default:
      return 'toggle_batch';
  }
}

export type { EngineId, InteractionModeId };
