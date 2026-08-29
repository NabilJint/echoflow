//! Wraps `enigo`: inserts transcribed text at the OS cursor, in whatever app
//! currently has focus.

use enigo::{Enigo, Keyboard, Settings};

pub use enigo::InputError;

/// Types `text` at the current cursor position via synthetic keystrokes.
/// macOS requires the Accessibility permission to be granted; Wayland
/// support is experimental (see spec 1, Text injection).
pub fn insert_text_at_cursor(text: &str) -> Result<(), InputError> {
    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|_| InputError::Simulate("failed to init enigo"))?;
    enigo.text(text)
}
