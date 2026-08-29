//! Wraps `global-hotkey`: registers the push to talk hotkey and exposes its
//! down/up events. The native event loop that pumps hotkey events is driven
//! by the host app (the Tauri runtime); this crate only registers the hotkey
//! and translates the raw events.

use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};

pub use global_hotkey::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyEvent {
    Pressed,
    Released,
}

/// The default push to talk hotkey per the repo conventions:
/// Cmd+Shift+Space on macOS, Ctrl+Shift+Space on Windows/Linux.
pub fn default_push_to_talk() -> HotKey {
    #[cfg(target_os = "macos")]
    let modifiers = Modifiers::SUPER | Modifiers::SHIFT;
    #[cfg(not(target_os = "macos"))]
    let modifiers = Modifiers::CONTROL | Modifiers::SHIFT;

    HotKey::new(Some(modifiers), Code::Space)
}

pub struct Hotkey {
    manager: GlobalHotKeyManager,
    hotkey: HotKey,
}

impl Hotkey {
    /// Registers the given hotkey with the OS. Must be called from the same
    /// thread that owns the native event loop.
    pub fn register(hotkey: HotKey) -> Result<Self, Error> {
        let manager = GlobalHotKeyManager::new()?;
        manager.register(hotkey)?;
        Ok(Self { manager, hotkey })
    }

    pub fn id(&self) -> u32 {
        self.hotkey.id()
    }

    pub fn unregister(&self) -> Result<(), Error> {
        self.manager.unregister(self.hotkey)
    }

    /// Translates a raw `global-hotkey` event into a `HotkeyEvent` if it
    /// matches this hotkey.
    pub fn translate(&self, event: &GlobalHotKeyEvent) -> Option<HotkeyEvent> {
        if event.id != self.hotkey.id() {
            return None;
        }
        match event.state {
            HotKeyState::Pressed => Some(HotkeyEvent::Pressed),
            HotKeyState::Released => Some(HotkeyEvent::Released),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_push_to_talk_is_space_with_the_platform_modifiers() {
        let hotkey = default_push_to_talk();

        assert_eq!(hotkey.key, Code::Space);
        #[cfg(target_os = "macos")]
        assert_eq!(hotkey.mods, Modifiers::SUPER | Modifiers::SHIFT);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(hotkey.mods, Modifiers::CONTROL | Modifiers::SHIFT);
    }

    #[test]
    fn default_push_to_talk_returns_the_same_hotkey_id_every_call() {
        // `HotKey::id()` is derived from mods+key, so two calls building the
        // same combo must agree; the app relies on this to keep re-deriving
        // the id instead of storing it.
        assert_eq!(default_push_to_talk().id(), default_push_to_talk().id());
    }

    #[test]
    fn translate_maps_registered_events_and_ignores_other_hotkeys() {
        let hotkey = Hotkey::register(default_push_to_talk())
            .expect("failed to register the push to talk hotkey for this test");

        let pressed = GlobalHotKeyEvent {
            id: hotkey.id(),
            state: HotKeyState::Pressed,
        };
        let released = GlobalHotKeyEvent {
            id: hotkey.id(),
            state: HotKeyState::Released,
        };
        let other_hotkey = GlobalHotKeyEvent {
            id: hotkey.id().wrapping_add(1),
            state: HotKeyState::Pressed,
        };

        assert_eq!(hotkey.translate(&pressed), Some(HotkeyEvent::Pressed));
        assert_eq!(hotkey.translate(&released), Some(HotkeyEvent::Released));
        assert_eq!(hotkey.translate(&other_hotkey), None);

        hotkey
            .unregister()
            .expect("failed to unregister test hotkey");
    }
}
