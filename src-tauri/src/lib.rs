mod config;
mod win32;

use config::{load_config, save_config, AppConfig, PinnedApp};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, State};
use win32::appbar::{
    apply_tool_window_style, get_primary_screen_size, register_bottom_appbar, unregister_appbar,
};
use win32::audio;
use win32::icons::get_icon_data_url;
use win32::system::{
    empty_recycle_bin, get_system_status, media_control, open_recycle_bin, open_start_menu,
    run_system_action, search_or_launch, SystemStatus,
};
use win32::taskbar::{is_native_taskbar_hidden, restore_native_taskbar, set_native_taskbar_visible};
use win32::windows::{
    close_window, focus_or_toggle_window, get_active_app_name,
    is_active_window_maximized_at_bottom, launch_app, list_open_windows, RunningApp,
};

pub struct SharedState {
    pub config: Mutex<AppConfig>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PinnedAppView {
    pub id: String,
    pub name: String,
    pub exe_path: String,
    pub args: Option<String>,
    pub icon: Option<String>,
    pub running_hwnds: Vec<isize>,
    pub is_focused: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DockStatePayload {
    pub pinned: Vec<PinnedAppView>,
    pub unpinned_running: Vec<RunningApp>,
    pub active_app_name: String,
    pub recycle_bin_items: i64,
    pub hide_native_taskbar: bool,
    pub dock_autohide: bool,
    pub dock_magnification: bool,
    pub should_autohide_now: bool,
}

fn build_dock_state(cfg: &AppConfig) -> DockStatePayload {
    let running = list_open_windows();
    let active_app_name = get_active_app_name();
    let sys = get_system_status();

    let mut pinned_views = Vec::with_capacity(cfg.pinned_apps.len());
    let mut matched_hwnds = Vec::new();

    for p in &cfg.pinned_apps {
        let p_lower = p.exe_path.to_lowercase();
        let mut hwnds = Vec::new();
        let mut focused = false;

        for r in &running {
            if !p_lower.is_empty() && r.exe_path.to_lowercase() == p_lower {
                hwnds.push(r.hwnd);
                matched_hwnds.push(r.hwnd);
                if r.is_focused {
                    focused = true;
                }
            }
        }

        let icon = get_icon_data_url(&p.exe_path, hwnds.first().copied());
        pinned_views.push(PinnedAppView {
            id: p.id.clone(),
            name: p.name.clone(),
            exe_path: p.exe_path.clone(),
            args: p.args.clone(),
            icon,
            running_hwnds: hwnds,
            is_focused: focused,
        });
    }

    let unpinned_running: Vec<RunningApp> = running
        .into_iter()
        .filter(|r| !matched_hwnds.contains(&r.hwnd))
        .collect();

    let should_autohide_now =
        cfg.dock_autohide && is_active_window_maximized_at_bottom(68);

    DockStatePayload {
        pinned: pinned_views,
        unpinned_running,
        active_app_name,
        recycle_bin_items: sys.recycle_bin_items,
        hide_native_taskbar: is_native_taskbar_hidden(),
        dock_autohide: cfg.dock_autohide,
        dock_magnification: cfg.dock_magnification,
        should_autohide_now,
    }
}

#[tauri::command]
fn get_dock_state(state: State<'_, Arc<SharedState>>) -> DockStatePayload {
    let cfg = state.config.lock().unwrap().clone();
    build_dock_state(&cfg)
}

#[tauri::command]
fn get_system_info() -> SystemStatus {
    get_system_status()
}

#[tauri::command]
fn cmd_focus_window(hwnd: isize) {
    focus_or_toggle_window(hwnd);
}

#[tauri::command]
fn cmd_close_window(hwnd: isize) {
    close_window(hwnd);
}

#[tauri::command]
fn cmd_launch_app(exe_path: String, args: Option<String>) -> Result<(), String> {
    launch_app(&exe_path, args.as_deref())
}

#[tauri::command]
fn cmd_open_start_menu() {
    open_start_menu();
}

#[tauri::command]
fn cmd_media_control(action: String) {
    media_control(&action);
}

#[tauri::command]
fn cmd_search_launch(query: String, state: State<'_, Arc<SharedState>>) -> Result<(), String> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Ok(());
    }

    // 1. Focus matching running window first
    let running = list_open_windows();
    if let Some(win) = running
        .iter()
        .find(|w| w.app_name.to_lowercase().contains(&q) || w.title.to_lowercase().contains(&q))
    {
        focus_or_toggle_window(win.hwnd);
        return Ok(());
    }

    // 2. Launch matching pinned app
    let cfg = state.config.lock().unwrap().clone();
    if let Some(pin) = cfg
        .pinned_apps
        .iter()
        .find(|p| p.name.to_lowercase().contains(&q))
    {
        return launch_app(&pin.exe_path, pin.args.as_deref());
    }

    // 3. Fallback: shell start (apps, URLs, commands)
    search_or_launch(&query)
}

#[tauri::command]
fn cmd_pin_app(
    name: String,
    exe_path: String,
    state: State<'_, Arc<SharedState>>,
) -> Result<(), String> {
    let mut cfg = state.config.lock().unwrap();
    let lower = exe_path.to_lowercase();
    if !cfg
        .pinned_apps
        .iter()
        .any(|p| p.exe_path.to_lowercase() == lower)
    {
        let next_id = cfg.pinned_apps.len() + 1;
        cfg.pinned_apps.push(PinnedApp {
            id: format!("pin_{}", next_id),
            name,
            exe_path,
            args: None,
        });
        save_config(&cfg)?;
    }
    Ok(())
}

#[tauri::command]
fn cmd_unpin_app(exe_path: String, state: State<'_, Arc<SharedState>>) -> Result<(), String> {
    let mut cfg = state.config.lock().unwrap();
    let lower = exe_path.to_lowercase();
    cfg.pinned_apps
        .retain(|p| p.exe_path.to_lowercase() != lower);
    save_config(&cfg)
}

#[tauri::command]
fn cmd_set_volume(percent: u8) -> Result<(), String> {
    audio::set_volume(percent)
}

#[tauri::command]
fn cmd_set_muted(muted: bool) -> Result<(), String> {
    audio::set_muted(muted)
}

#[tauri::command]
fn cmd_toggle_native_taskbar(
    hide: bool,
    state: State<'_, Arc<SharedState>>,
) -> Result<bool, String> {
    set_native_taskbar_visible(!hide);
    let mut cfg = state.config.lock().unwrap();
    cfg.hide_native_taskbar = hide;
    let _ = save_config(&cfg);
    Ok(hide)
}

#[tauri::command]
fn cmd_toggle_dock_autohide(
    enabled: bool,
    state: State<'_, Arc<SharedState>>,
) -> Result<bool, String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.dock_autohide = enabled;
    let _ = save_config(&cfg);
    Ok(enabled)
}

#[tauri::command]
fn cmd_toggle_dock_magnification(
    enabled: bool,
    state: State<'_, Arc<SharedState>>,
) -> Result<bool, String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.dock_magnification = enabled;
    let _ = save_config(&cfg);
    Ok(enabled)
}

#[tauri::command]
fn cmd_toggle_control_center(app: AppHandle) {
    if let Some(win) = app.get_webview_window("control-center") {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.hide();
        } else {
            let (screen_w, screen_h) = get_primary_screen_size();
            let cc_w = 330;
            let cc_h = 340;
            let x = (screen_w - cc_w - 16).max(0);
            let y = (screen_h - cc_h - 72).max(0);
            let _ = win.set_position(PhysicalPosition::new(x, y));
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

#[tauri::command]
fn cmd_hide_control_center(app: AppHandle) {
    if let Some(win) = app.get_webview_window("control-center") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn cmd_open_recycle_bin() -> Result<(), String> {
    open_recycle_bin()
}

#[tauri::command]
fn cmd_empty_recycle_bin() -> Result<(), String> {
    empty_recycle_bin()
}

#[tauri::command]
fn cmd_system_action(action: String) -> Result<(), String> {
    run_system_action(&action)
}

#[tauri::command]
fn cmd_quit_app(app: AppHandle) {
    cleanup_windows_shell();
    app.exit(0);
}

fn cleanup_windows_shell() {
    unregister_appbar();
    restore_native_taskbar();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_config = load_config();
    let shared = Arc::new(SharedState {
        config: Mutex::new(initial_config.clone()),
    });

    let _ = ctrlc::set_handler(move || {
        cleanup_windows_shell();
        std::process::exit(0);
    });

    let shared_for_setup = shared.clone();

    let app = tauri::Builder::default()
        .manage(shared)
        .invoke_handler(tauri::generate_handler![
            get_dock_state,
            get_system_info,
            cmd_focus_window,
            cmd_close_window,
            cmd_launch_app,
            cmd_open_start_menu,
            cmd_media_control,
            cmd_search_launch,
            cmd_pin_app,
            cmd_unpin_app,
            cmd_set_volume,
            cmd_set_muted,
            cmd_toggle_native_taskbar,
            cmd_toggle_dock_autohide,
            cmd_toggle_dock_magnification,
            cmd_toggle_control_center,
            cmd_hide_control_center,
            cmd_open_recycle_bin,
            cmd_empty_recycle_bin,
            cmd_system_action,
            cmd_quit_app,
        ])
        .setup(move |app| {
            let (screen_w, screen_h) = get_primary_screen_size();
            let bar_height = 60;
            let reserved_height = 66;
            let margin_x = 12;
            let bar_width = (screen_w - margin_x * 2).max(800);

            // Configure unified Lucent-style floating bar at bottom
            if let Some(dock) = app.get_webview_window("dock") {
                let _ = dock.set_size(PhysicalSize::new(bar_width as u32, bar_height as u32));
                let dock_x = (screen_w - bar_width) / 2;
                let dock_y = screen_h - bar_height - 6;
                let _ = dock.set_position(PhysicalPosition::new(dock_x, dock_y));
                if let Ok(hwnd) = dock.hwnd() {
                    let raw = hwnd.0 as isize;
                    apply_tool_window_style(raw);
                    register_bottom_appbar(raw, reserved_height, margin_x, bar_height);
                }
            }

            // Configure Control Center popover above bottom-right
            if let Some(cc) = app.get_webview_window("control-center") {
                let _ = cc.set_position(PhysicalPosition::new(
                    (screen_w - 346).max(0),
                    (screen_h - 340 - 72).max(0),
                ));
                if let Ok(hwnd) = cc.hwnd() {
                    apply_tool_window_style(hwnd.0 as isize);
                }
            }

            // Hide native Windows taskbar if enabled
            if initial_config.hide_native_taskbar {
                set_native_taskbar_visible(false);
            }

            // System Tray safety net
            let restore_item = MenuItem::with_id(
                app,
                "restore_taskbar",
                "Restaurar barra do Windows",
                true,
                None::<&str>,
            )?;
            let toggle_cc_item = MenuItem::with_id(
                app,
                "toggle_cc",
                "Abrir Control Center",
                true,
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(
                app,
                "quit",
                "Sair do hrztb (Restaurar barra)",
                true,
                None::<&str>,
            )?;
            let menu = Menu::with_items(app, &[&toggle_cc_item, &restore_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("hrztb — Smart Floating Bar")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "restore_taskbar" => {
                        restore_native_taskbar();
                    }
                    "toggle_cc" => {
                        cmd_toggle_control_center(app.clone());
                    }
                    "quit" => {
                        cleanup_windows_shell();
                        app.exit(0);
                    }
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app);

            // Real-time Rust polling loop for apps, CPU, RAM, Volume, Keyboard Layout
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut tick: u64 = 0;
                loop {
                    let cfg = shared_for_setup.config.lock().unwrap().clone();
                    let dock_state = build_dock_state(&cfg);
                    let _ = handle.emit("dock-state-updated", &dock_state);

                    if tick % 2 == 0 {
                        let sys = get_system_status();
                        let _ = handle.emit("system-status-updated", &sys);
                    }

                    tick = tick.wrapping_add(1);
                    std::thread::sleep(Duration::from_millis(600));
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("erro ao inicializar hrztb");

    app.run(|_app_handle, event| {
        if let RunEvent::Exit = event {
            cleanup_windows_shell();
        }
    });
}
