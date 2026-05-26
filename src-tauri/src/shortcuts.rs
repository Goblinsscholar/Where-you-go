use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, ShortcutState};

pub fn build_shortcut_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(move |app, shortcut, event| {
            if event.state == ShortcutState::Pressed {
                if shortcut.matches(Modifiers::CONTROL | Modifiers::SHIFT, Code::Space) {
                    crate::window::toggle_overlay(app);
                }
            }
        })
        .build()
}

pub fn register_shortcut(app: &AppHandle) {
    match app.global_shortcut().register("Ctrl+Shift+Space") {
        Ok(_) => log::info!("Global shortcut registered: Ctrl+Shift+Space"),
        Err(e) => log::warn!("Failed to register global shortcut: {}", e),
    }
}
