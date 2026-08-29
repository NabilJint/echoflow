//! Wraps `cpal` + `rubato`: captures the default input device while the
//! hotkey is held and resamples the captured buffer to 16kHz mono f32, the
//! format `whisper-rs` requires.

use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Sample, SampleFormat, Stream};
use rubato::{Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction};

pub const TARGET_SAMPLE_RATE: u32 = 16_000;

#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("no default input device found")]
    NoInputDevice,
    #[error(transparent)]
    Device(#[from] cpal::DevicesError),
    #[error(transparent)]
    DefaultStreamConfig(#[from] cpal::DefaultStreamConfigError),
    #[error(transparent)]
    BuildStream(#[from] cpal::BuildStreamError),
    #[error(transparent)]
    PlayStream(#[from] cpal::PlayStreamError),
    #[error(transparent)]
    Resample(#[from] rubato::ResampleError),
    #[error(transparent)]
    ResamplerConstruction(#[from] rubato::ResamplerConstructionError),
}

/// Captures microphone audio for the duration it is held, then resamples the
/// captured buffer to 16kHz mono f32 on `stop`.
pub struct Recorder {
    stream: Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    input_sample_rate: u32,
}

impl Recorder {
    /// Opens the default input device and starts capturing immediately.
    /// Buffers accumulate in memory until `stop` is called.
    pub fn start() -> Result<Self, AudioError> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or(AudioError::NoInputDevice)?;
        let config = device.default_input_config()?;
        let input_sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let sample_format = config.sample_format();

        let samples = Arc::new(Mutex::new(Vec::new()));
        let samples_cb = samples.clone();

        let err_fn = |err| eprintln!("echoflow-audio: input stream error: {err}");
        let stream_config = config.into();

        let stream = match sample_format {
            SampleFormat::F32 => device.build_input_stream(
                &stream_config,
                move |data: &[f32], _| push_mono(&samples_cb, data, channels),
                err_fn,
                None,
            )?,
            SampleFormat::I16 => device.build_input_stream(
                &stream_config,
                move |data: &[i16], _| {
                    let mono: Vec<f32> = data.iter().map(|s| s.to_float_sample()).collect();
                    push_mono(&samples_cb, &mono, channels)
                },
                err_fn,
                None,
            )?,
            SampleFormat::U16 => device.build_input_stream(
                &stream_config,
                move |data: &[u16], _| {
                    let mono: Vec<f32> = data.iter().map(|s| s.to_float_sample()).collect();
                    push_mono(&samples_cb, &mono, channels)
                },
                err_fn,
                None,
            )?,
            other => {
                return Err(AudioError::DefaultStreamConfig(
                    cpal::DefaultStreamConfigError::StreamTypeNotSupported,
                ))
                .map_err(|_: AudioError| {
                    panic!("unsupported sample format: {other:?}")
                })
            }
        };

        stream.play()?;

        Ok(Self {
            stream,
            samples,
            input_sample_rate,
        })
    }

    /// Stops capture and returns the buffer resampled to 16kHz mono f32.
    pub fn stop(self) -> Result<Vec<f32>, AudioError> {
        drop(self.stream);
        let captured = self.samples.lock().unwrap().clone();
        if captured.is_empty() || self.input_sample_rate == TARGET_SAMPLE_RATE {
            return Ok(captured);
        }
        resample(&captured, self.input_sample_rate, TARGET_SAMPLE_RATE)
    }
}

fn push_mono(buf: &Arc<Mutex<Vec<f32>>>, data: &[f32], channels: usize) {
    let mut out = buf.lock().unwrap();
    if channels <= 1 {
        out.extend_from_slice(data);
    } else {
        out.extend(data.chunks(channels).map(|frame| {
            frame.iter().sum::<f32>() / frame.len() as f32
        }));
    }
}

fn resample(input: &[f32], from_rate: u32, to_rate: u32) -> Result<Vec<f32>, AudioError> {
    let params = SincInterpolationParameters {
        sinc_len: 256,
        f_cutoff: 0.95,
        interpolation: SincInterpolationType::Linear,
        oversampling_factor: 256,
        window: WindowFunction::BlackmanHarris2,
    };
    let ratio = to_rate as f64 / from_rate as f64;
    let mut resampler = SincFixedIn::<f32>::new(ratio, 2.0, params, input.len(), 1)?;
    let output = resampler.process(&[input], None)?;
    Ok(output.into_iter().next().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_mono_passes_mono_input_through_unchanged() {
        let buf = Arc::new(Mutex::new(Vec::new()));
        push_mono(&buf, &[0.1, -0.2, 0.3], 1);
        assert_eq!(*buf.lock().unwrap(), vec![0.1, -0.2, 0.3]);
    }

    #[test]
    fn push_mono_averages_stereo_frames_into_one_channel() {
        let buf = Arc::new(Mutex::new(Vec::new()));
        // Two stereo frames: (1.0, 3.0) -> 2.0, (2.0, 4.0) -> 3.0.
        push_mono(&buf, &[1.0, 3.0, 2.0, 4.0], 2);
        assert_eq!(*buf.lock().unwrap(), vec![2.0, 3.0]);
    }

    #[test]
    fn push_mono_averages_multichannel_frames_beyond_stereo() {
        let buf = Arc::new(Mutex::new(Vec::new()));
        // One 4 channel frame, all equal, average must equal that value.
        push_mono(&buf, &[1.0, 1.0, 1.0, 1.0], 4);
        assert_eq!(*buf.lock().unwrap(), vec![1.0]);
    }

    #[test]
    fn push_mono_accumulates_across_multiple_calls() {
        let buf = Arc::new(Mutex::new(Vec::new()));
        push_mono(&buf, &[1.0, 3.0], 2);
        push_mono(&buf, &[5.0, 7.0], 2);
        assert_eq!(*buf.lock().unwrap(), vec![2.0, 6.0]);
    }

    #[test]
    fn push_mono_handles_an_empty_chunk_without_panicking() {
        let buf = Arc::new(Mutex::new(Vec::new()));
        push_mono(&buf, &[], 2);
        assert!(buf.lock().unwrap().is_empty());
    }

    #[test]
    fn resample_to_the_same_rate_keeps_the_sample_count_close() {
        // A full second, matching the other ratio tests below: the sinc
        // resampler has a fixed filter delay regardless of ratio, which is
        // a large fraction of a short buffer but small against a full
        // second, so a 5% tolerance is meaningful here and not just loose.
        let input = vec![0.0f32; TARGET_SAMPLE_RATE as usize];
        let output = resample(&input, TARGET_SAMPLE_RATE, TARGET_SAMPLE_RATE)
            .expect("resampling 1:1 should not fail");
        let diff = (output.len() as i64 - input.len() as i64).abs();
        assert!(
            diff <= input.len() as i64 / 20, // within 5%
            "expected output length close to {}, got {}",
            input.len(),
            output.len()
        );
    }

    #[test]
    fn resample_downsamples_48khz_to_16khz_by_roughly_a_third() {
        let input = vec![0.0f32; 48_000]; // 1 second at 48kHz
        let output = resample(&input, 48_000, TARGET_SAMPLE_RATE)
            .expect("downsampling 48kHz -> 16kHz should not fail");
        let expected = 16_000;
        let diff = (output.len() as i64 - expected as i64).abs();
        assert!(
            diff <= expected / 20, // within 5%
            "expected roughly {expected} samples at 16kHz, got {}",
            output.len()
        );
    }

    #[test]
    fn resample_upsamples_8khz_to_16khz_by_roughly_double() {
        let input = vec![0.0f32; 8_000]; // 1 second at 8kHz
        let output = resample(&input, 8_000, TARGET_SAMPLE_RATE)
            .expect("upsampling 8kHz -> 16kHz should not fail");
        let expected = 16_000;
        let diff = (output.len() as i64 - expected as i64).abs();
        assert!(
            diff <= expected / 20, // within 5%
            "expected roughly {expected} samples at 16kHz, got {}",
            output.len()
        );
    }

    #[test]
    fn resample_of_silence_stays_silent() {
        let input = vec![0.0f32; 48_000];
        let output = resample(&input, 48_000, TARGET_SAMPLE_RATE)
            .expect("resampling should not fail");
        assert!(
            output.iter().all(|s| s.abs() < 1e-4),
            "resampling silence should not introduce non-zero energy"
        );
    }
}
