use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
};

unsafe fn with_endpoint_volume<T, F>(f: F) -> Option<T>
where
    F: FnOnce(&IAudioEndpointVolume) -> windows::core::Result<T>,
{
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    let enumerator: IMMDeviceEnumerator =
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let device = enumerator
        .GetDefaultAudioEndpoint(eRender, eConsole)
        .ok()?;
    let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
    f(&endpoint).ok()
}

pub fn get_volume_and_mute() -> (u8, bool) {
    unsafe {
        with_endpoint_volume(|ep| {
            let scalar = ep.GetMasterVolumeLevelScalar()?;
            let muted = ep.GetMute()?.as_bool();
            Ok(((scalar * 100.0).round().clamp(0.0, 100.0) as u8, muted))
        })
        .unwrap_or((50, false))
    }
}

pub fn set_volume(percent: u8) -> Result<(), String> {
    let scalar = (percent.min(100) as f32) / 100.0;
    unsafe {
        with_endpoint_volume(|ep| {
            ep.SetMasterVolumeLevelScalar(scalar, std::ptr::null())?;
            if percent > 0 {
                let _ = ep.SetMute(false, std::ptr::null());
            }
            Ok(())
        })
        .ok_or_else(|| "Falha ao ajustar volume do sistema".to_string())
    }
}

pub fn set_muted(muted: bool) -> Result<(), String> {
    unsafe {
        with_endpoint_volume(|ep| ep.SetMute(muted, std::ptr::null()))
            .ok_or_else(|| "Falha ao alternar mudo".to_string())
    }
}
