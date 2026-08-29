//! Runtime smoke test: loads the bundled model and runs one transcription
//! pass, proving the whisper-rs binding actually works end to end (not just
//! that it compiles). Not part of the app; run manually with:
//!   cargo run -p echoflow-stt --example smoke -- <path-to-ggml-base.bin>

use std::env;

use echoflow_stt::SpeechToText;

fn main() {
    let model_path = env::args()
        .nth(1)
        .expect("usage: smoke <path-to-ggml-base.bin>");
    let stt = SpeechToText::load(model_path.as_ref()).expect("failed to load model");

    // 1 second of silence at 16kHz mono; enough to prove the whisper.cpp
    // pipeline runs without crashing and returns without panicking.
    let silence = vec![0.0f32; 16_000];
    let text = stt
        .transcribe(&silence, Some("en"))
        .expect("transcribe failed");
    println!("transcribed (expect empty/near-empty for silence): {text:?}");
}
