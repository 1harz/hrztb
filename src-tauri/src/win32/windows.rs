use crate::win32::icons::get_icon_data_url;
use serde::Serialize;
use std::mem::size_of;
use std::path::Path;
use std::process::Command;
use windows::core::PWSTR;
use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect,
    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    IsZoomed, PostMessageW, SetForegroundWindow, ShowWindow, GWL_EXSTYLE, SM_CYSCREEN, SW_MINIMIZE,
    SW_RESTORE, SW_SHOW, WM_CLOSE, WS_EX_TOOLWINDOW,
};

#[derive(Debug, Clone, Serialize)]
pub struct RunningApp {
    pub hwnd: isize,
    pub pid: u32,
    pub title: String,
    pub exe_path: String,
    pub app_name: String,
    pub is_focused: bool,
    pub is_minimized: bool,
    pub icon: Option<String>,
}

struct EnumContext {
    own_pid: u32,
    fg_hwnd: HWND,
    apps: Vec<RunningApp>,
}

fn friendly_name_from_exe(exe_path: &str, fallback_title: &str) -> String {
    if let Some(stem) = Path::new(exe_path).file_stem().and_then(|s| s.to_str()) {
        let lower = stem.to_lowercase();
        return match lower.as_str() {
            "explorer" => "Finder".into(),
            "msedge" => "Microsoft Edge".into(),
            "chrome" => "Google Chrome".into(),
            "firefox" => "Firefox".into(),
            "code" => "VS Code".into(),
            "notepad" => "Bloco de Notas".into(),
            "powershell" | "pwsh" | "windowsterminal" | "cmd" => "Terminal".into(),
            "calc" | "calculatorapp" => "Calculadora".into(),
            "spotify" => "Spotify".into(),
            "discord" => "Discord".into(),
            _ => {
                let mut chars = stem.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => fallback_title.to_string(),
                }
            }
        };
    }
    fallback_title.to_string()
}

unsafe fn get_process_exe_path(pid: u32) -> String {
    let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
        return String::new();
    };
    let mut buf = vec![0u16; 1024];
    let mut size = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(
        handle,
        PROCESS_NAME_FORMAT(0),
        PWSTR(buf.as_mut_ptr()),
        &mut size,
    );
    let _ = CloseHandle(handle);
    if ok.is_ok() {
        String::from_utf16_lossy(&buf[..size as usize])
    } else {
        String::new()
    }
}

unsafe fn get_window_title(hwnd: HWND) -> String {
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let copied = GetWindowTextW(hwnd, &mut buf);
    String::from_utf16_lossy(&buf[..copied as usize])
}

unsafe fn is_window_cloaked(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;
    let res = DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        &mut cloaked as *mut _ as *mut _,
        size_of::<u32>() as u32,
    );
    res.is_ok() && cloaked != 0
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut EnumContext);

    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }

    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
    if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
        return BOOL(1);
    }

    if is_window_cloaked(hwnd) {
        return BOOL(1);
    }

    let title = get_window_title(hwnd);
    if title.trim().is_empty()
        || title == "Program Manager"
        || title == "Windows Input Experience"
        || title == "Settings" && ex_style == 0
    {
        return BOOL(1);
    }

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 || pid == ctx.own_pid {
        return BOOL(1);
    }

    let exe_path = get_process_exe_path(pid);
    let lower_exe = exe_path.to_lowercase();
    if lower_exe.ends_with("textinputhost.exe")
        || lower_exe.ends_with("searchhost.exe")
        || lower_exe.ends_with("shellexperiencehost.exe")
        || lower_exe.ends_with("applicationframehost.exe") && title.is_empty()
    {
        return BOOL(1);
    }

    let app_name = friendly_name_from_exe(&exe_path, &title);
    let hwnd_raw = hwnd.0 as isize;
    let icon = get_icon_data_url(&exe_path, Some(hwnd_raw));

    ctx.apps.push(RunningApp {
        hwnd: hwnd_raw,
        pid,
        title,
        exe_path,
        app_name,
        is_focused: hwnd == ctx.fg_hwnd,
        is_minimized: IsIconic(hwnd).as_bool(),
        icon,
    });

    BOOL(1)
}

pub fn list_open_windows() -> Vec<RunningApp> {
    unsafe {
        let mut ctx = EnumContext {
            own_pid: GetCurrentProcessId(),
            fg_hwnd: GetForegroundWindow(),
            apps: Vec::new(),
        };
        let _ = EnumWindows(
            Some(enum_windows_proc),
            LPARAM(&mut ctx as *mut _ as isize),
        );
        ctx.apps
    }
}

pub fn get_active_app_name() -> String {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return "Finder".into();
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == 0 || pid == GetCurrentProcessId() {
            return "Finder".into();
        }
        let exe_path = get_process_exe_path(pid);
        let title = get_window_title(fg);
        if exe_path.is_empty() && title.is_empty() {
            return "Finder".into();
        }
        friendly_name_from_exe(&exe_path, &title)
    }
}

pub fn focus_or_toggle_window(hwnd_raw: isize) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let fg = GetForegroundWindow();
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        } else if fg == hwnd {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

pub fn close_window(hwnd_raw: isize) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

pub fn launch_app(exe_path: &str, args: Option<&str>) -> Result<(), String> {
    let mut cmd = Command::new(exe_path);
    if let Some(a) = args {
        if !a.trim().is_empty() {
            cmd.args(a.split_whitespace());
        }
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn is_active_window_maximized_at_bottom(dock_height: i32) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return false;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            return false;
        }
        if IsZoomed(fg).as_bool() {
            return true;
        }
        let mut rect = RECT::default();
        if GetWindowRect(fg, &mut rect).is_ok() {
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            return rect.bottom >= screen_h - dock_height;
        }
        false
    }
}
