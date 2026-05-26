use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub fn create_overlay_window(app: &AppHandle) {
    if app.get_webview_window("overlay").is_some() {
        return;
    }

    let _ = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html".into()))
        .fullscreen(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()
        .inspect_err(|e| log::error!("Failed to create overlay window: {}", e));
}

pub fn show_overlay(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.show();
        let _ = window.set_focus();
        let _ = app.emit("overlay:shown", ());
    }
}

pub fn hide_overlay(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.hide();
        let _ = app.emit("overlay:hidden", ());
    }
}

pub fn toggle_overlay(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        if window.is_visible().unwrap_or(false) {
            hide_overlay(app);
        } else {
            show_overlay(app);
        }
    }
}
