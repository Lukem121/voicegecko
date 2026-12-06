import { log } from '@acme/observability/log';
import { invoke } from '@tauri-apps/api/core';
import { emit } from '@tauri-apps/api/event';
import { toast } from 'sonner';

import {
  isSpeechModelsReady,
} from '~/lib/model-bootstrap';
import {
  showMicrophoneNotFoundNotification,
} from '~/lib/gecko-bar-notifications';
import { performanceTracker } from '~/lib/performance-tracker';
import { dictionaryService } from '~/services/dictionary.service';
import { useEventStore } from '~/stores/event.store';
import { useSettingsStore } from '~/stores/settings.store';

const DEVICE_UNAVAILABLE_PATTERN =
  /not found|no default.*(audio|input) device|no default input device|no longer available|unplugged/i;

export type RecordingOptions = {
  device?: string;
  playStartSound?: boolean;
  playEndSound?: boolean;
  isKeyboardShortcut?: boolean;
  mode?: string;
  outputTarget?: 'paste_only' | 'box_only' | 'score_only';
  showLivePreview?: boolean;
};

export class RecordingService {
  private static instance: RecordingService | undefined;

  private isToggling = false;
  private isPushToTalkActive = false;
  private startInFlight: Promise<void> | null = null;

  private constructor() {
    // Private constructor to prevent instantiation
  }

  static getInstance(): RecordingService {
    RecordingService.instance ??= new RecordingService();
    return RecordingService.instance;
  }

  /**
   * Toggle recording on/off
   */
  async toggleRecording(options: RecordingOptions = {}): Promise<void> {
    if (this.isToggling) {
      return;
    }

    this.isToggling = true;

    try {
      const { recordingStatus } = useEventStore.getState();

      if (recordingStatus === 'idle') {
        await this.startRecording(options);
      } else if (recordingStatus === 'recording') {
        await this.stopRecording(options);
      } else if (recordingStatus === 'processing') {
        // Recording is processing, ignoring toggle
      } else {
        // Recording in error state, attempting to start...
        await this.startRecording(options);
      }
    } finally {
      setTimeout(() => {
        this.isToggling = false;
      }, 200);
    }
  }

  /**
   * Start push-to-talk recording
   */
  async startPushToTalk(options: RecordingOptions = {}): Promise<void> {
    if (this.isPushToTalkActive) {
      return;
    }

    this.isPushToTalkActive = true;
    const { recordingStatus } = useEventStore.getState();

    if (recordingStatus === 'idle') {
      await this.startRecording({
        ...options,
        mode: options.mode ?? 'ptt_batch',
      });
    }
  }

  /**
   * Stop push-to-talk recording
   */
  async stopPushToTalk(options: RecordingOptions = {}): Promise<void> {
    if (!this.isPushToTalkActive) {
      return;
    }

    this.isPushToTalkActive = false;
    await this.awaitStartIfNeeded();
    const { recordingStatus } = useEventStore.getState();

    if (recordingStatus === 'recording') {
      await this.stopRecording(options);
    }
  }

  /**
   * Release push-to-talk recording
   */
  async releasePushToTalk(options: RecordingOptions = {}): Promise<void> {
    if (!this.isPushToTalkActive) {
      return;
    }

    this.isPushToTalkActive = false;
    await this.awaitStartIfNeeded();
    const { recordingStatus } = useEventStore.getState();

    if (recordingStatus === 'recording') {
      await this.stopRecording(options);
    } else {
      // If recording was somehow stopped already, still unmute system audio
      const { settings } = useSettingsStore.getState();
      if (settings.audio.muteSystemAudio) {
        try {
          await invoke('unmute_system_audio');
        } catch (error) {
          log.warn('Failed to unmute system audio:', error);
        }
      }
    }
  }

  private async awaitStartIfNeeded(): Promise<void> {
    if (this.startInFlight) {
      await this.startInFlight.catch(() => undefined);
    }
  }

  /**
   * Start recording with proper error handling and notifications
   */
  private async startRecording(options: RecordingOptions): Promise<void> {
    const pending = this.doStartRecording(options);
    this.startInFlight = pending;
    try {
      await pending;
    } finally {
      if (this.startInFlight === pending) {
        this.startInFlight = null;
      }
    }
  }

  private async doStartRecording(options: RecordingOptions): Promise<void> {
    const mode = options.mode === 'ptt_batch' ? 'ptt_batch' : 'toggle_batch';

    const modelsReady = options.outputTarget === 'score_only' || await isSpeechModelsReady();
    if (!modelsReady) {
      let description =
        'Keep VoiceGecko open. Open Settings → Speed & accuracy to see download progress.';
      try {
        const engine = await invoke<string>('get_dictation_engine');
        if (engine === 'nemotron_nvfp4') {
          description = 'Nemotron NVFP4 needs setup. Check it in Speed & accuracy or switch to Whisper.';
        } else {
          const setup = await invoke<{ message: string }>('get_speech_setup_status');
          if (setup.message) {
            description = setup.message;
          }
        }
      } catch {
        // Keep the default description.
      }
      toast.info('Speech models are still setting up', {
        description,
        duration: 10_000,
        action: {
          label: 'Open',
          onClick: () => {
            void emit('navigate', '/settings/engine-lab');
          },
        },
      });
      useEventStore.getState().setRecordingError(description);
      return;
    }

    try {
      void dictionaryService.getDictionaryPrompt().catch(() => undefined);

      const { settings } = useSettingsStore.getState();
      const deviceName = options.device ?? settings.audio.selectedDevice?.name;

      let captureStarted = false;
      try {
        // Open the mic immediately so speech is captured during session setup.
        const capturePromise = invoke('start_recording', {
          device: deviceName,
        }).then(() => {
          captureStarted = true;
          if (settings.audio.muteSystemAudio) {
            void invoke('mute_system_audio').catch((error) => {
              log.warn('Failed to mute system audio:', error);
            });
          }
        });

        const sessionPromise = invoke('start_dictation_session', {
          request: {
            mode,
            showLivePreview: options.showLivePreview,
            outputTarget:
              options.outputTarget ??
              (settings.personalization.autoPasteOnCompletion
                ? 'paste_only'
                : 'box_only'),
            audioPipeline: {
              enableDenoise: settings.audio.pipeline.enableDenoise,
              enableHighPass: settings.audio.pipeline.enableHighPass,
              enableTrimSilence:
                settings.audio.pipeline.enableTrimSilence ?? true,
              highPassHz: settings.audio.pipeline.highPassHz ?? 80,
              targetRms: settings.audio.pipeline.targetRms ?? 0.22,
            },
            devContext: settings.dictation.devContext,
            forceDeveloperProfile: settings.dictation.forceDeveloperProfile,
          },
        });

        const results = await Promise.allSettled([capturePromise, sessionPromise]);
        const failure = results.find((result) => result.status === 'rejected');
        if (failure) {
          throw failure.reason;
        }
        useEventStore.getState().setRecordingStatus('recording');
      } catch (error) {
        if (captureStarted) {
          await invoke('cancel_recording').catch(() => undefined);
          if (settings.audio.muteSystemAudio) {
            await invoke('unmute_system_audio').catch(() => undefined);
          }
        }
        await invoke('cancel_dictation_session').catch(() => undefined);

        const message =
          typeof error === 'string'
            ? error
            : error instanceof Error
              ? error.message
              : 'Could not start dictation';
        const isDeviceUnavailable = DEVICE_UNAVAILABLE_PATTERN.test(message);
        if (isDeviceUnavailable) {
          throw error;
        }
        log.warn('Failed to start dictation session:', error);
        useEventStore.getState().setRecordingError(message);
        toast.error('Could not start dictation', { description: message });
        return;
      }

      if (options.playStartSound ?? this.shouldPlayStartSound()) {
        void this.playNotificationSound('Start');
      }
    } catch (error) {
      log.error(error, 'Failed to start recording:');

      const errorMessage =
        typeof error === 'string'
          ? error
          : (error instanceof Error ? error.message : String(error));
      const isDeviceUnavailable = DEVICE_UNAVAILABLE_PATTERN.test(errorMessage);

      if (isDeviceUnavailable) {
        useEventStore.getState().setRecordingError(errorMessage);
        await showMicrophoneNotFoundNotification();
        return;
      }

      throw error;
    }
  }

  /**
   * Stop recording with proper error handling and dictation
   */
  private async stopRecording(options: RecordingOptions): Promise<void> {
    await this.awaitStartIfNeeded();

    try {
      // Set processing state immediately to avoid UI gap
      useEventStore.getState().setRecordingStatus('processing');

      // OPTIMIZATION: Audio processing now starts internal dictation directly in Rust
      // This eliminates the 267ms data transfer overhead by keeping audio processing and
      // dictation entirely in Rust without round-trip through frontend
      const stopMeta = await invoke<{
        durationSecs: number;
        sampleRate: number;
        sampleCount: number;
      }>('stop_recording');

      log.info('[PERF] Capture stopped; dictation started in Rust', {
        durationSecs: stopMeta.durationSecs,
        sampleCount: stopMeta.sampleCount,
        sampleRate: stopMeta.sampleRate,
      });

      // Mark when recording is complete - dictation already started internally
      performanceTracker.markPhase('recordingStopTime');

      // Unmute system audio if it was muted
      const { settings } = useSettingsStore.getState();
      if (settings.audio.muteSystemAudio) {
        try {
          await invoke('unmute_system_audio');
        } catch (error) {
          log.warn('Failed to unmute system audio:', error);
          // Don't fail dictation if unmuting fails
        }
      }

      if (options.playEndSound ?? this.shouldPlayEndSound()) {
        void this.playNotificationSound('End');
      }

      // OPTIMIZATION: Skip frontend dictation call - it's already happening internally in Rust
      // This saves ~267ms of data serialization and transfer overhead
      log.info(
        '[PERF] ⚡ Skipping frontend dictation call - already started internally in Rust'
      );
    } catch (error) {
      log.error(error, 'Failed to stop recording:');
      await invoke('cancel_dictation_session').catch(() => undefined);
      if (useSettingsStore.getState().settings.audio.muteSystemAudio) {
        await invoke('unmute_system_audio').catch(() => undefined);
      }
      const eventStore = useEventStore.getState();
      eventStore.resetDictationState();
      eventStore.setRecordingError(error instanceof Error ? error.message : String(error));
      throw error;
    }
  }

  /**
   * Cancel recording without dictation - discards audio completely
   */
  async cancelRecording(_options: RecordingOptions = {}): Promise<void> {
    await this.awaitStartIfNeeded();

    try {
      log.info('[RecordingService] Canceling recording...');

      await invoke('cancel_recording');
      await invoke('cancel_dictation_session').catch(() => undefined);

      // Unmute system audio if it was muted
      const { settings } = useSettingsStore.getState();
      if (settings.audio.muteSystemAudio) {
        try {
          await invoke('unmute_system_audio');
        } catch (error) {
          log.warn('Failed to unmute system audio:', error);
        }
      }

      log.info('[RecordingService] Recording canceled successfully');
    } catch (error) {
      log.error(error, 'Failed to cancel recording:');
      throw error;
    }
  }

  /**
   * Play notification sound with proper error handling
   */
  async playNotificationSound(variant: 'Start' | 'End'): Promise<void> {
    try {
      const { settings } = useSettingsStore.getState();
      log.info(
        `[RecordingService] Playing ${variant} sound: ${settings.audio.selectedSound}.mp3`
      );

      await invoke('play_notification_sound', {
        soundName: `${settings.audio.selectedSound}.mp3`,
        variant,
      });

      log.info(`[RecordingService] ✅ ${variant} sound played successfully`);
    } catch (error) {
      log.error(
        error,
        `[RecordingService] ❌ Failed to play ${variant} sound:`
      );
      // Don't throw - notification sound failure shouldn't stop recording
    }
  }

  /**
   * Determine if start sound should be played based on settings
   */
  private shouldPlayStartSound(): boolean {
    const { settings } = useSettingsStore.getState();

    // First check if interaction sounds are enabled
    if (!settings.personalization.interactionSounds) {
      return false;
    }

    // Then check notification timing settings
    return (
      settings.audio.notificationTiming === 'start_stop' ||
      settings.audio.notificationTiming === 'start_completion'
    );
  }

  /**
   * Determine if end sound should be played based on settings
   */
  private shouldPlayEndSound(): boolean {
    const { settings } = useSettingsStore.getState();

    // First check if interaction sounds are enabled
    if (!settings.personalization.interactionSounds) {
      return false;
    }

    // Only play end sound on recording stop if timing is "start_stop"
    // "completion_only" and "start_completion" timings are handled by dictation service
    return settings.audio.notificationTiming === 'start_stop';
  }


  /**
   * Reset all flags (useful for cleanup)
   */
  reset(): void {
    this.isToggling = false;
    this.isPushToTalkActive = false;
    this.startInFlight = null;
  }
}

export const recordingService = RecordingService.getInstance();
