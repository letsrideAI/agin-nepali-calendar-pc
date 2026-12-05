#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, PhysicalPosition, Position,
};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_notification::NotificationExt;

struct TrayState(Mutex<Option<TrayIcon>>);

#[tauri::command]
fn update_tray_badge(
    state: tauri::State<'_, TrayState>,
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    tooltip: String,
    title: Option<String>,
) -> Result<(), String> {
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| "Invalid image dimensions".to_string())?;

    if rgba.len() != expected_len {
        return Err("RGBA byte length does not match width * height * 4".to_string());
    }

    let guard = state.0.lock().map_err(|_| "Tray lock poisoned".to_string())?;
    let Some(tray) = guard.as_ref() else {
        return Err("Tray icon not initialized".to_string());
    };

    let img = Image::new_owned(rgba, width, height);
    tray.set_icon(Some(img)).map_err(|e| e.to_string())?;
    tray.set_tooltip(Some(tooltip)).map_err(|e| e.to_string())?;

    #[cfg(target_os = "macos")]
    {
        tray.set_title(title.as_deref())
            .map_err(|e| e.to_string())?;
    }

    #[cfg(not(target_os = "macos"))]
    let _ = title;

    Ok(())
}

#[tauri::command]
fn send_desktop_notification(app: AppHandle, title: String, body: String) -> Result<(), String> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .manage(TrayState(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            update_tray_badge,
            send_desktop_notification
        ])
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let show_item = MenuItem::with_id(app, "show", "Show / Hide Widget", true, None::<&str>)?;
            let reminders_item = MenuItem::with_id(app, "reminders", "Reminders & Alerts", true, None::<&str>)?;
            let refresh_item = MenuItem::with_id(app, "refresh", "Refresh Calendar", true, None::<&str>)?;
            let reset_pos_item = MenuItem::with_id(app, "reset_pos", "Reset Position", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &reminders_item,
                    &refresh_item,
                    &reset_pos_item,
                    &quit_item,
                ],
            )?;

            let mut builder = TrayIconBuilder::with_id("main")
                .menu(&menu)
                .tooltip("Agin Nepali Calendar")
                .show_menu_on_left_click(false);

            if let Some(icon) = app.default_window_icon().cloned() {
                builder = builder.icon(icon);
            }

            let tray = builder
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            if win.is_visible().unwrap_or(false) {
                                let _ = win.hide();
                            } else {
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                    }
                    "reminders" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                            let _ = win.eval("if (typeof openRemindersDrawer === 'function') { openRemindersDrawer(true); }");
                        }
                    }
                    "refresh" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.eval("if (typeof performFullRefresh === 'function') { performFullRefresh(); } else { window.location.reload(); }");
                        }
                    }
                    "reset_pos" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.set_position(Position::Physical(PhysicalPosition { x: 40, y: 40 }));
                            let _ = win.eval("localStorage.removeItem('agin_pos_x'); localStorage.removeItem('agin_pos_y');");
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(win) = app.get_webview_window("main") {
                            if win.is_visible().unwrap_or(false) {
                                let _ = win.hide();
                            } else {
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                    }
                })
                .build(app)?;

            if let Ok(mut guard) = app.state::<TrayState>().0.lock() {
                *guard = Some(tray);
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Agin Nepali Calendar");
}
