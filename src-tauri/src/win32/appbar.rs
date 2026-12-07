use std::mem::size_of;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABE_BOTTOM, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE,
    HWND_TOPMOST, SM_CXSCREEN, SM_CYSCREEN, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};

static REGISTERED_APPBAR_HWND: AtomicIsize = AtomicIsize::new(0);

pub fn apply_tool_window_style(hwnd_raw: isize) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new_style = (ex_style | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

pub fn register_bottom_appbar(hwnd_raw: isize, reserved_height: i32, margin_x: i32, bar_height: i32) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let (screen_w, screen_h) = get_primary_screen_size();

        let mut abd = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            uEdge: ABE_BOTTOM,
            rc: RECT {
                left: 0,
                top: screen_h - reserved_height,
                right: screen_w,
                bottom: screen_h,
            },
            ..Default::default()
        };

        SHAppBarMessage(ABM_NEW, &mut abd);
        SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        abd.rc.top = abd.rc.bottom - reserved_height;
        SHAppBarMessage(ABM_SETPOS, &mut abd);

        // Position our floating pill cleanly inside the reserved bottom band
        let bar_w = (screen_w - margin_x * 2).max(800);
        let bar_x = (screen_w - bar_w) / 2;
        let bar_y = screen_h - bar_height - 6;

        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            bar_x,
            bar_y,
            bar_w,
            bar_height,
            SWP_NOACTIVATE,
        );

        REGISTERED_APPBAR_HWND.store(hwnd_raw, Ordering::SeqCst);
    }
}

pub fn unregister_appbar() {
    let hwnd_raw = REGISTERED_APPBAR_HWND.swap(0, Ordering::SeqCst);
    if hwnd_raw == 0 {
        return;
    }
    unsafe {
        let mut abd = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: HWND(hwnd_raw as *mut _),
            ..Default::default()
        };
        SHAppBarMessage(ABM_REMOVE, &mut abd);
    }
}

pub fn get_primary_screen_size() -> (i32, i32) {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        (w, h)
    }
}
