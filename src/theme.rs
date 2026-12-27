use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;
use suite_theme::shared;
use suite_tokens::{palette as suite_palette, to_colorref, App as SuiteApp, Mode as SuiteMode};
use windows_sys::Win32::Foundation::COLORREF;
use windows_sys::Win32::Graphics::Gdi::AddFontMemResourceEx;
use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

pub struct ClipColors {
    pub bg: COLORREF,
    pub surface: COLORREF,
    pub surface_2: COLORREF,
    pub surface_3: COLORREF,
    pub border: COLORREF,
    pub border_strong: COLORREF,
    pub text: COLORREF,
    pub text_2: COLORREF,
    pub text_3: COLORREF,
    pub accent: COLORREF,
    pub accent_fill: COLORREF,
    pub accent_hover: COLORREF,
    pub on_accent: COLORREF,
    pub signal_text: COLORREF,
    pub ok: COLORREF,
}

pub fn is_light() -> bool {
    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let value: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    rc == 0 && data != 0
}

/// The suite's shared theme file, its stamp when it was read, and whether to use it.
struct Suite {
    on: bool,
    stamp: Option<(SystemTime, u64)>,
    file: Option<shared::Shared>,
}

static SUITE: Mutex<Suite> = Mutex::new(Suite {
    on: false,
    stamp: None,
    file: None,
});

pub fn set_suite_theme(on: bool) {
    if let Ok(mut suite) = SUITE.lock() {
        suite.on = on;
    }
    refresh();
}

/// Reads the theme file again if it, or the setting, changed. True if colors may differ.
pub fn refresh() -> bool {
    let Ok(mut suite) = SUITE.lock() else {
        return false;
    };
    let stamp = if suite.on { shared::stamp() } else { None };
    if stamp == suite.stamp {
        return false;
    }
    suite.stamp = stamp;
    suite.file = stamp
        .and_then(|_| shared::load(SuiteApp::Clip))
        .map(|(file, _)| file);
    true
}

/// True if the shared theme file decides the colors.
pub fn from_suite() -> bool {
    SUITE.lock().is_ok_and(|s| s.file.is_some())
}

pub fn colors() -> ClipColors {
    let mode = if is_light() {
        SuiteMode::Light
    } else {
        SuiteMode::Dark
    };
    let file = SUITE
        .lock()
        .ok()
        .and_then(|s| s.file.as_ref().map(|f| f.palette(SuiteApp::Clip, mode)));
    let p = file.unwrap_or_else(|| suite_palette(SuiteApp::Clip, mode));
    ClipColors {
        bg: to_colorref(p.bg),
        surface: to_colorref(p.surface),
        surface_2: to_colorref(p.surface_2),
        surface_3: to_colorref(p.surface_3),
        border: to_colorref(p.border),
        border_strong: to_colorref(p.border_strong),
        text: to_colorref(p.text),
        text_2: to_colorref(p.text_2),
        text_3: to_colorref(p.text_3),
        accent: to_colorref(p.accent),
        accent_fill: to_colorref(p.accent_fill),
        accent_hover: to_colorref(p.accent_text),
        on_accent: to_colorref(p.on_accent),
        signal_text: to_colorref(p.signal_text),
        ok: to_colorref(p.ok),
    }
}

pub fn ui_font_face() -> &'static str {
    static FACE: OnceLock<&'static str> = OnceLock::new();
    FACE.get_or_init(|| {
        const GEIST: &[u8] = include_bytes!("../vendor/suite-tokens/fonts/Geist.ttf");
        const GEIST_MONO: &[u8] = include_bytes!("../vendor/suite-tokens/fonts/GeistMono.ttf");
        let mut loaded = false;
        for bytes in [GEIST, GEIST_MONO] {
            let mut count: u32 = 0;
            let h = unsafe {
                AddFontMemResourceEx(
                    bytes.as_ptr().cast(),
                    bytes.len() as u32,
                    std::ptr::null(),
                    std::ptr::addr_of_mut!(count),
                )
            };
            if !h.is_null() {
                loaded = true;
            }
        }
        if loaded {
            suite_tokens::font::SANS
        } else {
            "Segoe UI"
        }
    })
}
