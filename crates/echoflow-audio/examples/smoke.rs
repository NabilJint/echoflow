//! Runtime smoke test: opens the default input device, captures ~1s, and
//! resamples to 16kHz mono. Proves the cpal + rubato pipeline actually runs
//! (not just compiles). Not part of the app; run manually with:
//!   cargo run -p echoflow-audio --example smoke

use std::thread::sleep;
use std::time::Duration;

use echoflow_audio::Recorder;

fn main() {
    let recorder = Recorder::start().expect("failed to start recording");
    sleep(Duration::from_millis(1000));
    let samples = recorder.stop().expect("failed to stop recording");
    println!(
        "captured and resampled {} samples ({:.2}s at 16kHz)",
        samples.len(),
        samples.len() as f32 / 16_000.0
    );
}
