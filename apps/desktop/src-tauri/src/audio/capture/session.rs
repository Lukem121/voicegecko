use cpal::traits::{DeviceTrait, StreamTrait};
use crossbeam_channel::{bounded, unbounded, Receiver, RecvTimeoutError, Sender};
use ringbuf::traits::{Consumer, Observer};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

use crate::audio::capture::ring::{
    split_ring, SampleConsumer, SampleProducer, DEFAULT_RING_CAPACITY,
};
use crate::audio::capture::stream::build_ring_push_stream;
use crate::audio::devices::resolve_input_device;
use crate::audio::hub::StreamingAudioHub;
use crate::audio::pipeline::MonoResampler;

const POST_ROLL: Duration = Duration::from_millis(550);
const QUIET_POST_ROLL: Duration = Duration::from_millis(150);
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);

enum CaptureCommand {
    Stop,
    Cancel,
}

pub struct CaptureHandle {
    thread: JoinHandle<Vec<f32>>,
    stop_tx: Sender<CaptureCommand>,
}

impl CaptureHandle {
    pub fn start(
        app: AppHandle,
        device: Option<String>,
        streaming_hub: Option<Arc<StreamingAudioHub>>,
        fast_finish: bool,
    ) -> Result<Self, String> {
        let (stop_tx, stop_rx) = unbounded::<CaptureCommand>();
        let (ready_tx, ready_rx) = bounded::<Result<(), String>>(1);

        let thread = thread::spawn(move || {
            run_capture(app, device, streaming_hub, fast_finish, stop_rx, ready_tx)
        });

        match ready_rx.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok(())) => Ok(Self { thread, stop_tx }),
            Ok(Err(msg)) => {
                let _ = thread.join();
                Err(msg)
            }
            Err(RecvTimeoutError::Timeout) => {
                let _ = stop_tx.send(CaptureCommand::Cancel);
                let _ = thread.join();
                Err("Timed out opening microphone".to_string())
            }
            Err(RecvTimeoutError::Disconnected) => {
                let _ = thread.join();
                Err("Capture thread exited before the microphone opened".to_string())
            }
        }
    }

    pub fn stop(self) -> Result<Vec<f32>, String> {
        self.finish(CaptureCommand::Stop)
    }

    pub fn cancel(self) {
        let _ = self.finish(CaptureCommand::Cancel);
    }

    fn finish(self, command: CaptureCommand) -> Result<Vec<f32>, String> {
        self.stop_tx
            .send(command)
            .map_err(|e| format!("Failed to signal capture stop: {e}"))?;

        self.thread
            .join()
            .map_err(|_| "Capture thread panicked".to_string())
    }
}

fn fail_open(ready_tx: &Sender<Result<(), String>>, msg: String) -> Vec<f32> {
    log::error!("audio:capture: {msg}");
    let _ = ready_tx.send(Err(msg));
    Vec::new()
}

fn run_capture(
    app: AppHandle,
    device: Option<String>,
    streaming_hub: Option<Arc<StreamingAudioHub>>,
    fast_finish: bool,
    stop_rx: Receiver<CaptureCommand>,
    ready_tx: Sender<Result<(), String>>,
) -> Vec<f32> {
    let input_device = match resolve_input_device(device.as_deref()) {
        Ok(d) => d,
        Err(err_msg) => {
            return fail_open(&ready_tx, err_msg);
        }
    };

    let config = match input_device.default_input_config() {
        Ok(cfg) => cfg,
        Err(e) => {
            return fail_open(
                &ready_tx,
                format!("Failed to get default input config: {e}"),
            );
        }
    };

    let input_sample_rate = config.sample_rate().0;
    let input_channels = config.channels();
    let chunk_size = 1024;
    let stream_config: cpal::StreamConfig = config.clone().into();

    let (producer, consumer) = split_ring(DEFAULT_RING_CAPACITY);
    let worker_stop = Arc::new(AtomicBool::new(false));

    let worker_hub = streaming_hub.clone();
    let worker_stop_flag = worker_stop.clone();
    let worker_handle = spawn_capture_worker(
        consumer,
        worker_stop_flag,
        input_sample_rate,
        input_channels,
        chunk_size,
        worker_hub,
        app.clone(),
    );

    let app_err = app.clone();
    let err_fn = move |err: cpal::StreamError| {
        let _ = app_err.emit("recording-error", err.to_string());
        log::error!("audio:capture: stream error: {err}");
    };

    macro_rules! start_stream {
        ($t:ty) => {{
            let prod: SampleProducer = producer.clone();
            let app_level = app.clone();
            let mut last_emit = Instant::now();
            let capture_start = last_emit;
            let last_audio_ms = Arc::new(AtomicU64::new(0));
            let last_audible_ms = Arc::new(AtomicU64::new(0));
            let callback_audio_ms = last_audio_ms.clone();
            let callback_audible_ms = last_audible_ms.clone();

            let stream = match build_ring_push_stream::<$t>(
                &input_device,
                &stream_config,
                prod,
                move |level| {
                    let now = Instant::now();
                    if fast_finish {
                        let elapsed = now.duration_since(capture_start).as_millis() as u64;
                        if !level.is_silence || level.peak >= 0.008 {
                            callback_audible_ms.store(elapsed, Ordering::Relaxed);
                        }
                        callback_audio_ms.store(elapsed, Ordering::Release);
                    }
                    if now.duration_since(last_emit) >= Duration::from_millis(33) {
                        let _ = app_level.emit("audio-level", level);
                        last_emit = now;
                    }
                },
                err_fn,
            ) {
                Ok(s) => s,
                Err(e) => {
                    worker_stop.store(true, Ordering::SeqCst);
                    let _ = worker_handle.join();
                    return fail_open(&ready_tx, format!("Failed to build input stream: {e}"));
                }
            };

            if let Err(e) = stream.play() {
                worker_stop.store(true, Ordering::SeqCst);
                let _ = worker_handle.join();
                return fail_open(&ready_tx, format!("Failed to start input stream: {e}"));
            }

            let _ = ready_tx.send(Ok(()));

            if matches!(stop_rx.recv(), Ok(CaptureCommand::Stop)) {
                if fast_finish {
                    let stopped_at = Instant::now();
                    loop {
                        let since_stop = stopped_at.elapsed();
                        let elapsed = capture_start.elapsed().as_millis() as u64;
                        let last_audio = last_audio_ms.load(Ordering::Acquire);
                        let last_audible = last_audible_ms.load(Ordering::Relaxed);
                        if since_stop >= POST_ROLL
                            || (since_stop >= QUIET_POST_ROLL
                                && capture_is_quiet(elapsed, last_audio, last_audible))
                        {
                            break;
                        }
                        thread::sleep(
                            Duration::from_millis(15).min(POST_ROLL.saturating_sub(since_stop)),
                        );
                    }
                } else {
                    thread::sleep(POST_ROLL);
                }
            }

            drop(stream);
            worker_stop.store(true, Ordering::SeqCst);

            worker_handle.join().unwrap_or_default()
        }};
    }

    match config.sample_format() {
        cpal::SampleFormat::I16 => start_stream!(i16),
        cpal::SampleFormat::U16 => start_stream!(u16),
        cpal::SampleFormat::F32 => start_stream!(f32),
        other => {
            worker_stop.store(true, Ordering::SeqCst);
            let _ = worker_handle.join();
            fail_open(
                &ready_tx,
                format!("Unsupported input sample format: {other:?}"),
            )
        }
    }
}

fn capture_is_quiet(elapsed: u64, last_audio: u64, last_audible: u64) -> bool {
    last_audio > 0
        && elapsed.saturating_sub(last_audio) <= 80
        && last_audio.saturating_sub(last_audible) >= 250
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_finish_shortens_the_tail_only_after_measured_silence() {
        assert!(capture_is_quiet(1000, 990, 720));
        assert!(!capture_is_quiet(1000, 990, 980));
        assert!(!capture_is_quiet(1000, 850, 600));
        assert!(!capture_is_quiet(1000, 0, 0));
    }
}

fn spawn_capture_worker(
    mut consumer: SampleConsumer,
    stop: Arc<AtomicBool>,
    input_sample_rate: u32,
    input_channels: u16,
    chunk_size: usize,
    hub: Option<Arc<StreamingAudioHub>>,
    app: AppHandle,
) -> JoinHandle<Vec<f32>> {
    thread::spawn(move || {
        let mut resampler = match MonoResampler::new(input_sample_rate, input_channels, chunk_size)
        {
            Ok(r) => r,
            Err(e) => {
                let _ = app.emit("recording-error", e);
                return Vec::new();
            }
        };

        let mut output = Vec::new();
        let mut scratch = vec![0.0f32; 4096];

        while !stop.load(Ordering::Acquire) || consumer.occupied_len() > 0 {
            let n = consumer.pop_slice(&mut scratch);
            if n > 0 {
                resampler.push_interleaved(&scratch[..n], &mut output, hub.as_ref());
            } else if !stop.load(Ordering::Acquire) {
                thread::sleep(Duration::from_micros(200));
            }
        }

        resampler.flush(&mut output, hub.as_ref());
        output
    })
}
