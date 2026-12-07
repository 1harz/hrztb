use crate::win32::audio;
use serde::Serialize;
use std::mem::size_of;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use windows::core::PCWSTR;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, GetKeyboardLayout, KEYEVENTF_KEYUP, VK_LWIN, VK_MEDIA_NEXT_TRACK,
    VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
};
use windows::Win32::UI::Shell::{
    SHEmptyRecycleBinW, SHQueryRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI,
    SHERB_NOSOUND, SHQUERYRBINFO,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

#[derive(Debug, Clone, Serialize)]
pub struct SystemStatus {
    pub battery_percent: u8,
    pub battery_charging: bool,
    pub has_battery: bool,
    pub volume: u8,
    pub muted: bool,
    pub recycle_bin_items: i64,
    pub cpu_percent: u8,
    pub ram_percent: u8,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub keyboard_layout: String,
}

static PREV_CPU_TIMES: OnceLock<Mutex<Option<(u64, u64, u64)>>> = OnceLock::new();

fn filetime_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn sample_cpu_percent() -> u8 {
    unsafe {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_err() {
            return 0;
        }
        let i = filetime_to_u64(idle);
        let k = filetime_to_u64(kernel);
        let u = filetime_to_u64(user);

        let lock = PREV_CPU_TIMES.get_or_init(|| Mutex::new(None));
        let mut guard = lock.lock().unwrap();
        let pct = if let Some((pi, pk, pu)) = *guard {
            let di = i.saturating_sub(pi);
            let dk = k.saturating_sub(pk);
            let du = u.saturating_sub(pu);
            let total = dk + du;
            if total > 0 {
                let busy = total.saturating_sub(di);
                ((busy as f64 / total as f64) * 100.0)
                    .round()
                    .clamp(0.0, 100.0) as u8
            } else {
                0
            }
        } else {
            0
        };
        *guard = Some((i, k, u));
        pct
    }
}

fn sample_ram() -> (u8, f32, f32) {
    unsafe {
        let mut mem = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem).is_ok() {
            let total_gb = mem.ullTotalPhys as f32 / (1024.0 * 1024.0 * 1024.0);
            let used_gb =
                (mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys)) as f32 / (1024.0 * 1024.0 * 1024.0);
            (
                mem.dwMemoryLoad.min(100) as u8,
                (used_gb * 10.0).round() / 10.0,
                (total_gb * 10.0).round() / 10.0,
            )
        } else {
            (0, 0.0, 0.0)
        }
    }
}

fn get_keyboard_layout_code() -> String {
    unsafe {
        let fg = GetForegroundWindow();
        let tid = if !fg.0.is_null() {
            GetWindowThreadProcessId(fg, None)
        } else {
            0
        };
        let hkl = GetKeyboardLayout(tid);
        let lang_id = (hkl.0 as usize) & 0xFFFF;
        let primary = lang_id & 0x03FF;
        match primary {
            0x16 => "POR".into(),
            0x09 => "ENG".into(),
            0x0A => "ESP".into(),
            0x0C => "FRA".into(),
            0x07 => "DEU".into(),
            0x10 => "ITA".into(),
            0x11 => "JPN".into(),
            0x12 => "KOR".into(),
            0x19 => "RUS".into(),
            0x04 => "ZHO".into(),
            _ => "POR".into(),
        }
    }
}

pub fn get_system_status() -> SystemStatus {
    let (battery_percent, battery_charging, has_battery) = unsafe {
        let mut sps = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut sps).is_ok() {
            let no_bat = sps.BatteryFlag == 128 || sps.BatteryLifePercent == 255;
            let pct = if no_bat {
                100
            } else {
                sps.BatteryLifePercent.min(100)
            };
            let charging = sps.ACLineStatus == 1;
            (pct, charging, !no_bat)
        } else {
            (100, true, false)
        }
    };

    let (volume, muted) = audio::get_volume_and_mute();

    let recycle_bin_items = unsafe {
        let mut info = SHQUERYRBINFO {
            cbSize: size_of::<SHQUERYRBINFO>() as u32,
            ..Default::default()
        };
        if SHQueryRecycleBinW(PCWSTR::null(), &mut info).is_ok() {
            info.i64NumItems
        } else {
            0
        }
    };

    let cpu_percent = sample_cpu_percent();
    let (ram_percent, ram_used_gb, ram_total_gb) = sample_ram();
    let keyboard_layout = get_keyboard_layout_code();

    SystemStatus {
        battery_percent,
        battery_charging,
        has_battery,
        volume,
        muted,
        recycle_bin_items,
        cpu_percent,
        ram_percent,
        ram_used_gb,
        ram_total_gb,
        keyboard_layout,
    }
}

pub fn open_start_menu() {
    unsafe {
        keybd_event(VK_LWIN.0 as u8, 0, Default::default(), 0);
        keybd_event(VK_LWIN.0 as u8, 0, KEYEVENTF_KEYUP, 0);
    }
}

pub fn media_control(action: &str) {
    let vk = match action {
        "play_pause" => VK_MEDIA_PLAY_PAUSE.0 as u8,
        "next" => VK_MEDIA_NEXT_TRACK.0 as u8,
        "prev" => VK_MEDIA_PREV_TRACK.0 as u8,
        _ => return,
    };
    unsafe {
        keybd_event(vk, 0, Default::default(), 0);
        keybd_event(vk, 0, KEYEVENTF_KEYUP, 0);
    }
}

pub fn search_or_launch(query: &str) -> Result<(), String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    // Launch command, URL, or Windows app via shell start
    Command::new("cmd")
        .args(["/C", "start", "", trimmed])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn open_recycle_bin() -> Result<(), String> {
    Command::new("explorer.exe")
        .arg("shell:RecycleBinFolder")
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn empty_recycle_bin() -> Result<(), String> {
    unsafe {
        SHEmptyRecycleBinW(
            None,
            PCWSTR::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
        .map_err(|e| e.to_string())
    }
}

pub fn run_system_action(action: &str) -> Result<(), String> {
    match action {
        "lock" => unsafe { LockWorkStation().map_err(|e| e.to_string()) },
        "sleep" => Command::new("rundll32.exe")
            .args(["powrprof.dll,SetSuspendState", "0,1,0"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "restart" => Command::new("shutdown")
            .args(["/r", "/t", "0"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "shutdown" => Command::new("shutdown")
            .args(["/s", "/t", "0"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "settings" => Command::new("cmd")
            .args(["/C", "start", "ms-settings:"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "wifi_settings" => Command::new("cmd")
            .args(["/C", "start", "ms-settings:network-wifi"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "bluetooth_settings" => Command::new("cmd")
            .args(["/C", "start", "ms-settings:bluetooth"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "language_settings" => Command::new("cmd")
            .args(["/C", "start", "ms-settings:regionlanguage"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "calendar" => Command::new("cmd")
            .args(["/C", "start", "outlookcal:"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "task_manager" => Command::new("taskmgr.exe")
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        "explorer" => Command::new("explorer.exe")
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        _ => Err(format!("Acao desconhecida: {}", action)),
    }
}
