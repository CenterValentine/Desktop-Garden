//! Global keyboard shortcuts — they work while any app is in front.
//!
//! Registered from Rust (not the UI) so they keep working while every window
//! is hidden.

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// ⌃⌥V opens the clip picker.
///
/// Not ⌘⇧V: a global shortcut takes the key combination away from every other
/// app, and ⌘⇧V is "Paste and Match Style" in most of them.
fn picker_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyV)
}

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state() == ShortcutState::Pressed && *shortcut == picker_shortcut() {
                toggle_picker(app);
            }
        })
        .build()
}

pub fn register<R: Runtime>(app: &AppHandle<R>) -> Result<(), tauri_plugin_global_shortcut::Error> {
    app.global_shortcut().register(picker_shortcut())
}

/// Temporary: shows or hides the ordinary main window. The floating panel that
/// doesn't take focus from the app you're working in is the next test build.
fn toggle_picker<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let in_front = window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false);
    if in_front {
        let _ = window.hide();
    } else {
        let _ = window.show();
        let _ = window.set_focus();
    }
}
