use std::path::PathBuf;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::w;

pub fn settings_folder() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default().join("Hinagata")
}

/// The language of Windows itself, not the one of its dates and numbers.
pub fn language() -> String {
    let mut names = [0u16; 512];
    let (mut count, mut length) = (0, names.len() as u32);
    // SAFETY: the buffer is as long as it says. Without success it stays zero.
    unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut length) };
    String::from_utf16_lossy(names.split(|unit| *unit == 0).next().unwrap_or_default())
}

/// "Text size" in the accessibility settings of Windows, from 1.0 to 2.25.
pub fn text_scale() -> f32 {
    let (mut percent, mut size) = (100u32, size_of::<u32>() as u32);
    // SAFETY: Windows writes one number, for which there is room.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Accessibility"),
            w!("TextScaleFactor"),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut percent).cast(),
            &raw mut size,
        )
    };
    if read == ERROR_SUCCESS { percent.clamp(100, 225) as f32 / 100. } else { 1. }
}
