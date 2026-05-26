use tauri::{
    AppHandle,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    menu::{Menu, MenuItem},
};
use tauri_plugin_autostart::ManagerExt;

pub fn setup_tray(app: &AppHandle) {
    let is_autostart = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart_label = if is_autostart { "Disable Auto-start" } else { "Enable Auto-start" };

    let toggle_item = MenuItem::with_id(app, "toggle", "Toggle Overlay (Ctrl+Shift+Space)", true, None::<&str>)
        .expect("failed to create menu item");
    let autostart_item = MenuItem::with_id(app, "autostart", autostart_label, true, None::<&str>)
        .expect("failed to create menu item");
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)
        .expect("failed to create menu item");

    let autostart_item_for_handler = autostart_item.clone();

    let menu = Menu::with_items(app, &[&toggle_item, &autostart_item, &quit_item])
        .expect("failed to create menu");

    let _tray = TrayIconBuilder::new()
        .tooltip("Where You Go")
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(move |app, event| {
            match event.id.as_ref() {
                "toggle" => crate::window::toggle_overlay(app),
                "autostart" => {
                    let enabled = app.autolaunch().is_enabled().unwrap_or(false);
                    if enabled {
                        let _ = app.autolaunch().disable();
                        let _ = autostart_item_for_handler.set_text("Enable Auto-start");
                    } else {
                        let _ = app.autolaunch().enable();
                        let _ = autostart_item_for_handler.set_text("Disable Auto-start");
                    }
                }
                "quit" => app.exit(0),
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up, ..
            } = event {
                crate::window::toggle_overlay(tray.app_handle());
            }
        })
        .build(app)
        .expect("failed to build tray");
}
