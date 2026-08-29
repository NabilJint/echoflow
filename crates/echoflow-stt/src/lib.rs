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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// The bundled model lives in echoflow-app's resources dir and is
    /// gitignored (see .gitignore: it's ~148MB, fetched by CI or by hand,
    /// not committed). These tests are `#[ignore]`d so a normal `cargo test`
    /// run doesn't fail on a clean checkout; run with
    /// `cargo test -p echoflow-stt -- --ignored` once the model is present.
    fn bundled_model_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../echoflow-app/resources/ggml-base.bin")
    }

    #[test]
    #[ignore = "needs the bundled ggml-base.bin model on disk"]
    fn load_reads_the_bundled_model_without_error() {
        SpeechToText::load(&bundled_model_path()).expect("model should load");
    }

    #[test]
    #[ignore = "needs the bundled ggml-base.bin model on disk"]
    fn transcribe_of_silence_returns_without_panicking() {
        let stt = SpeechToText::load(&bundled_model_path()).expect("model should load");
        let silence = vec![0.0f32; 16_000]; // 1s at 16kHz
        let text = stt
            .transcribe(&silence, Some("en"))
            .expect("transcribing silence should not error");
        // whisper.cpp's own convention for a silent/no-speech buffer; this
        // pins the observed behavior so a regression (panic, garbage output,
        // or a changed convention) is caught.
        assert!(
            text.is_empty() || text.contains("BLANK_AUDIO") || text.contains("MUSIC"),
            "unexpected transcription of silence: {text:?}"
        );
    }

    #[test]
    fn load_reports_an_error_for_a_missing_model_file() {
        let missing = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("no-such-model.bin");
        assert!(SpeechToText::load(&missing).is_err());
    }
}
