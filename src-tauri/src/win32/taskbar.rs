use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, ShowWindow, SW_HIDE, SW_SHOW,
};

static TASKBAR_HIDDEN: AtomicBool = AtomicBool::new(false);

pub fn is_native_taskbar_hidden() -> bool {
    TASKBAR_HIDDEN.load(Ordering::SeqCst)
}

pub fn set_native_taskbar_visible(visible: bool) {
    let cmd = if visible { SW_SHOW } else { SW_HIDE };
    unsafe {
        if let Ok(hwnd) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !hwnd.0.is_null() {
                let _ = ShowWindow(hwnd, cmd);
            }
        }
        // Also hide/show secondary monitor taskbars
        let mut prev = HWND::default();
        loop {
            match FindWindowExW(HWND::default(), prev, w!("Shell_SecondaryTrayWnd"), None) {
                Ok(hwnd) if !hwnd.0.is_null() => {
                    let _ = ShowWindow(hwnd, cmd);
                    prev = hwnd;
                }
                _ => break,
            }
        }
    }
    TASKBAR_HIDDEN.store(!visible, Ordering::SeqCst);
}

pub fn restore_native_taskbar() {
    set_native_taskbar_visible(true);
}
