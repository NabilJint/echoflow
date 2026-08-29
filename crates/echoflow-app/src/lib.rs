use std::path::PathBuf;

use echoflow_hotkey::{default_push_to_talk, Hotkey, HotkeyEvent};
use echoflow_stt::SpeechToText;
use global_hotkey::GlobalHotKeyEvent;
use tauri::Manager;

fn model_path(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .resolve(
            "resources/ggml-base.bin",
            tauri::path::BaseDirectory::Resource,
        )
        .expect("bundled ggml-base.bin resource is missing")
}

/// Owns the dictation pipeline state (the in-flight recording, the lazily
/// loaded STT model). Lives entirely on the hotkey listener thread so
/// `cpal::Stream`, which is not `Send`/`Sync` on every platform, never has
/// to cross a thread boundary.
struct Pipeline {
    app: tauri::AppHandle,
    recorder: Option<echoflow_audio::Recorder>,
    stt: Option<SpeechToText>,
}

impl Pipeline {
    fn new(app: tauri::AppHandle) -> Self {
        Self {
            app,
            recorder: None,
            stt: None,
        }
    }

    fn handle(&mut self, event: HotkeyEvent) {
        match event {
            HotkeyEvent::Pressed => match echoflow_audio::Recorder::start() {
                Ok(recorder) => self.recorder = Some(recorder),
                Err(err) => eprintln!("echoflow: failed to start recording: {err}"),
            },
            HotkeyEvent::Released => self.finish_recording(),
        }
    }

    fn finish_recording(&mut self) {
        let Some(recorder) = self.recorder.take() else {
            return;
        };
        let audio = match recorder.stop() {
            Ok(audio) => audio,
            Err(err) => {
                eprintln!("echoflow: failed to stop recording: {err}");
                return;
            }
        };
        if audio.is_empty() {
            return;
        }

        if self.stt.is_none() {
            let path = model_path(&self.app);
            match SpeechToText::load(&path) {
                Ok(stt) => self.stt = Some(stt),
                Err(err) => {
                    eprintln!("echoflow: failed to load STT model at {path:?}: {err}");
                    return;
                }
            }
        }

        let text = match self.stt.as_ref().unwrap().transcribe(&audio, None) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("echoflow: transcription failed: {err}");
                return;
            }
        };
        if text.is_empty() {
            return;
        }
        if let Err(err) = echoflow_inject::insert_text_at_cursor(&text) {
            eprintln!("echoflow: text injection failed: {err}");
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    // `Recorder` wraps a platform audio stream that is not `Send`/`Sync` on
    // every OS, so the hotkey and the pipeline it drives must stay on this
    // thread (the same thread the event loop below runs on) rather than
    // being handed to a spawned thread or Tauri's managed state.
    let hotkey = Hotkey::register(default_push_to_talk())
        .expect("failed to register the push to talk hotkey");
    let mut pipeline = Pipeline::new(app.handle().clone());

    app.run(move |_app_handle, event| {
        if let tauri::RunEvent::MainEventsCleared = event {
            while let Ok(raw_event) = GlobalHotKeyEvent::receiver().try_recv() {
                if let Some(hotkey_event) = hotkey.translate(&raw_event) {
                    pipeline.handle(hotkey_event);
                }
            }
        }
    });
}
