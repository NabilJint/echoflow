//! Wraps `whisper-rs`: loads the bundled GGML model and transcribes a 16kHz
//! mono f32 buffer to text. GPU backends (Metal/CUDA/Vulkan) are opt in via
//! Cargo features; the default build is CPU only.

use std::path::Path;

use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

#[derive(Debug, thiserror::Error)]
pub enum SttError {
    #[error(transparent)]
    Whisper(#[from] whisper_rs::WhisperError),
}

pub struct SpeechToText {
    context: WhisperContext,
}

impl SpeechToText {
    /// Loads the GGML model bundled at `model_path` (the app's own resource
    /// directory; never downloaded, so the pipeline makes no network calls).
    pub fn load(model_path: &Path) -> Result<Self, SttError> {
        let context = WhisperContext::new_with_params(
            model_path,
            WhisperContextParameters::default(),
        )?;
        Ok(Self { context })
    }

    /// Transcribes a 16kHz mono f32 buffer. `language` is a BCP-47 style
    /// code (e.g. "en"), or `None` to auto detect.
    pub fn transcribe(&self, audio: &[f32], language: Option<&str>) -> Result<String, SttError> {
        let mut state = self.context.create_state()?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(language);
        params.set_print_progress(false);
        params.set_print_special(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        state.full(params, audio)?;

        let num_segments = state.full_n_segments();
        let mut text = String::new();
        for i in 0..num_segments {
            if let Some(segment) = state.get_segment(i) {
                text.push_str(&segment.to_string());
            }
        }
        Ok(text.trim().to_string())
    }
}
