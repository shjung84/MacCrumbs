use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalPosition, Manager, WindowEvent};
use tauri_plugin_autostart::ManagerExt;

use crate::commands::{scan_core, AppState};

pub const TRAY_WINDOW: &str = "tray";
pub const MAIN_WINDOW: &str = "main";
const BG_INTERVAL: Duration = Duration::from_secs(30 * 60);

const EDGE_MARGIN: f64 = 8.0;

/// 화면 오른쪽 끝에 붙이고 메뉴바 바로 아래. 논리 좌표
pub fn popover_position(screen_x: f64, screen_y: f64, screen_w: f64, menubar_h: f64, win_w: f64) -> (f64, f64) {
    (screen_x + screen_w - win_w - EDGE_MARGIN, screen_y + menubar_h + EDGE_MARGIN / 2.0)
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(TRAY_WINDOW) {
        let _ = w.hide();
    }
    if let Some(w) = app.get_webview_window(MAIN_WINDOW) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn toggle_popover(app: &AppHandle, rect: tauri::Rect) {
    let Some(win) = app.get_webview_window(TRAY_WINDOW) else { return };
    if win.is_visible().unwrap_or(false) {
        let _ = win.hide();
        return;
    }
    let scale = win.scale_factor().unwrap_or(1.0);
    let icon = rect.position.to_logical::<f64>(scale);
    let menubar_h = rect.size.to_logical::<f64>(scale).height;
    let width = win.inner_size().map(|s| s.to_logical::<f64>(scale).width).unwrap_or(360.0);
    // 아이콘이 있는 모니터 기준. 못 찾으면 아이콘 위치를 화면 오른쪽 끝으로 간주
    let (sx, sy, sw) = win
        .available_monitors()
        .ok()
        .and_then(|ms| {
            ms.into_iter().find(|m| {
                let p = m.position().to_logical::<f64>(m.scale_factor());
                let s = m.size().to_logical::<f64>(m.scale_factor());
                icon.x >= p.x && icon.x < p.x + s.width
            })
        })
        .map(|m| {
            let p = m.position().to_logical::<f64>(m.scale_factor());
            let s = m.size().to_logical::<f64>(m.scale_factor());
            (p.x, p.y, s.width)
        })
        .unwrap_or((0.0, 0.0, icon.x + width));
    let (x, y) = popover_position(sx, sy, sw, menubar_h, width);
    let _ = win.set_position(LogicalPosition::new(x, y));
    let _ = win.show();
    let _ = win.set_focus();
    let _ = app.emit_to(TRAY_WINDOW, "tray:shown", ());
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let autostart = app.autolaunch().is_enabled().unwrap_or(false);
    let open = MenuItem::with_id(app, "open", "대시보드 열기", true, None::<&str>)?;
    let auto = CheckMenuItem::with_id(app, "autostart", "로그인 시 자동 시작", true, autostart, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "CleanMac 종료", true, None::<&str>)?;
    Menu::with_items(app, &[&open, &auto, &PredefinedMenuItem::separator(app)?, &quit])
}

/// 백그라운드 스캔: 시작 직후 1회 + 30분마다, large_files 제외
fn spawn_background_scan(app: AppHandle) {
    std::thread::spawn(move || loop {
        let state = app.state::<AppState>();
        if !state.scanning.load(Ordering::SeqCst) {
            let scan = scan_core(&app, true);
            crate::commands::store(&state, scan);
            let _ = app.emit("bg:scan", ());
        }
        std::thread::sleep(BG_INTERVAL);
    });
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let icon = Image::from_bytes(include_bytes!("../icons/tray@2x.png"))?;
    let menu = build_menu(app)?;
    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .icon_as_template(false)
        .tooltip("CleanMac")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "open" => show_main(app),
            "autostart" => {
                let m = app.autolaunch();
                let enabled = m.is_enabled().unwrap_or(false);
                let _ = if enabled { m.disable() } else { m.enable() };
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = e {
                toggle_popover(tray.app_handle(), rect);
            }
        })
        .build(app)?;

    if let Some(w) = app.get_webview_window(TRAY_WINDOW) {
        let wc = w.clone();
        w.on_window_event(move |e| {
            if let WindowEvent::Focused(false) = e {
                let _ = wc.hide();
            }
        });
    }
    if let Some(w) = app.get_webview_window(MAIN_WINDOW) {
        let wc = w.clone();
        w.on_window_event(move |e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let _ = wc.hide();
            }
        });
    }
    spawn_background_scan(app.clone());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popover_sticks_to_screen_right_below_menubar() {
        // 1440 폭 화면, 메뉴바 24px, 창 360px → x = 1440-360-8, y = 24+4
        assert_eq!(popover_position(0.0, 0.0, 1440.0, 24.0, 360.0), (1072.0, 28.0));
        // 보조 모니터 (x 오프셋 1440)
        assert_eq!(popover_position(1440.0, 0.0, 1920.0, 24.0, 360.0), (2992.0, 28.0));
    }
}
