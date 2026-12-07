use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{ImageBuffer, ImageFormat, Rgba};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::Cursor;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::sync::{Mutex, OnceLock};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetIconInfo, SendMessageTimeoutW, HICON, ICONINFO, ICON_BIG, ICON_SMALL2,
    SMTO_ABORTIFHUNG, WM_GETICON,
};

static ICON_CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, Option<String>>> {
    ICON_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

pub fn get_icon_data_url(exe_path: &str, hwnd: Option<isize>) -> Option<String> {
    let key = exe_path.to_lowercase();
    if !key.is_empty() {
        if let Ok(guard) = cache().lock() {
            if let Some(cached) = guard.get(&key) {
                return cached.clone();
            }
        }
    }

    let mut result = None;

    // 1. Try extracting from executable path via SHGetFileInfoW
    if !exe_path.is_empty() {
        result = extract_icon_from_path(exe_path);
    }

    // 2. Fallback to window's HICON if path icon failed
    if result.is_none() {
        if let Some(raw_hwnd) = hwnd {
            result = extract_icon_from_hwnd(raw_hwnd);
        }
    }

    if !key.is_empty() {
        if let Ok(mut guard) = cache().lock() {
            guard.insert(key, result.clone());
        }
    }

    result
}

fn extract_icon_from_path(exe_path: &str) -> Option<String> {
    unsafe {
        let wide = to_wide(exe_path);
        let mut shfi = SHFILEINFOW::default();
        let res = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            Default::default(),
            Some(&mut shfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if res == 0 || shfi.hIcon.is_invalid() {
            return None;
        }
        let data = hicon_to_png_data_url(shfi.hIcon);
        let _ = DestroyIcon(shfi.hIcon);
        data
    }
}

fn extract_icon_from_hwnd(raw_hwnd: isize) -> Option<String> {
    unsafe {
        let hwnd = HWND(raw_hwnd as *mut _);
        let mut icon_ptr: usize = 0;
        let _ = SendMessageTimeoutW(
            hwnd,
            WM_GETICON,
            WPARAM(ICON_BIG as usize),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            100,
            Some(&mut icon_ptr),
        );
        if icon_ptr == 0 {
            let _ = SendMessageTimeoutW(
                hwnd,
                WM_GETICON,
                WPARAM(ICON_SMALL2 as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                100,
                Some(&mut icon_ptr),
            );
        }
        if icon_ptr == 0 {
            return None;
        }
        hicon_to_png_data_url(HICON(icon_ptr as *mut _))
    }
}

unsafe fn hicon_to_png_data_url(hicon: HICON) -> Option<String> {
    let mut icon_info = ICONINFO::default();
    if GetIconInfo(hicon, &mut icon_info).is_err() {
        return None;
    }

    let hbm_color = icon_info.hbmColor;
    let hbm_mask = icon_info.hbmMask;

    let result = if !hbm_color.is_invalid() {
        let mut bmp = BITMAP::default();
        let got = GetObjectW(
            hbm_color,
            size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut _),
        );
        if got > 0 && bmp.bmWidth > 0 && bmp.bmHeight > 0 {
            let width = bmp.bmWidth as u32;
            let height = bmp.bmHeight as u32;

            let mut bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: bmp.bmWidth,
                    biHeight: -bmp.bmHeight, // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };

            let mut pixels = vec![0u8; (width * height * 4) as usize];
            let hdc = CreateCompatibleDC(None);
            let lines = GetDIBits(
                hdc,
                hbm_color,
                0,
                height,
                Some(pixels.as_mut_ptr() as *mut _),
                &mut bi,
                DIB_RGB_COLORS,
            );
            let _ = DeleteDC(hdc);

            if lines > 0 {
                // Convert BGRA -> RGBA and check if alpha channel is all zero
                let mut has_alpha = false;
                for chunk in pixels.chunks_exact_mut(4) {
                    chunk.swap(0, 2); // B <-> R
                    if chunk[3] != 0 {
                        has_alpha = true;
                    }
                }
                if !has_alpha {
                    for chunk in pixels.chunks_exact_mut(4) {
                        if chunk[0] != 0 || chunk[1] != 0 || chunk[2] != 0 {
                            chunk[3] = 255;
                        }
                    }
                }

                if let Some(img) = ImageBuffer::<Rgba<u8>, _>::from_raw(width, height, pixels) {
                    let mut buf = Cursor::new(Vec::new());
                    if img.write_to(&mut buf, ImageFormat::Png).is_ok() {
                        let b64 = STANDARD.encode(buf.into_inner());
                        Some(format!("data:image/png;base64,{}", b64))
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    if !hbm_color.is_invalid() {
        let _ = DeleteObject(hbm_color);
    }
    if !hbm_mask.is_invalid() {
        let _ = DeleteObject(hbm_mask);
    }

    result
}
