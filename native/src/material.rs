//! Window backdrop integration. Thin acrylic uses the Win32 tinted-acrylic path.
use crate::Theme;
use gpui::{Div, Window, WindowBackgroundAppearance, div, prelude::*, rgba};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backdrop {
    #[default]
    Solid,
    Mica,
    MicaAlt,
    Acrylic,
    ThinAcrylic,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackdropStatus {
    Applied(Backdrop),
    Fallback { requested: Backdrop, reason: String },
}
impl BackdropStatus {
    pub fn is_applied(&self) -> bool {
        matches!(self, Self::Applied(_))
    }
}

/// Call after creating the window and whenever the material or theme changes.
/// Use a transparent root for Applied materials. Keep the returned status so
/// the root can use an opaque Fluent surface when the OS rejects the effect.
pub fn apply(window: &mut Window, backdrop: Backdrop, theme: Theme) -> BackdropStatus {
    window.set_background_appearance(WindowBackgroundAppearance::Transparent);
    match platform::apply(window, backdrop, theme) {
        Ok(()) => BackdropStatus::Applied(backdrop),
        Err(reason) => {
            window.set_background_appearance(WindowBackgroundAppearance::Opaque);
            BackdropStatus::Fallback {
                requested: backdrop,
                reason,
            }
        }
    }
}

pub fn surface(theme: Theme, status: &BackdropStatus) -> Div {
    theme.page().when(
        status.is_applied() && !matches!(status, BackdropStatus::Applied(Backdrop::Solid)),
        |s| s.bg(rgba(0)),
    )
}

/// Tint layer for a flyout placed over the host backdrop. GPUI 0.2 does not
/// sample and blur arbitrary content behind individual elements.
#[derive(Clone, Copy, Debug)]
pub struct AcrylicBrush {
    pub tint: u32,
    pub fallback: u32,
}
impl AcrylicBrush {
    pub fn new(theme: Theme, thin: bool) -> Self {
        Self {
            tint: (theme.background & !255) | if thin { 0x28 } else { 0xb3 },
            fallback: theme.background,
        }
    }
    pub fn panel(self, backdrop_available: bool) -> Div {
        div().bg(rgba(if backdrop_available {
            self.tint
        } else {
            self.fallback
        }))
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::*;
    pub fn apply(_: &Window, backdrop: Backdrop, _: Theme) -> Result<(), String> {
        if backdrop == Backdrop::Solid {
            Ok(())
        } else {
            Err("Native Windows backdrops require Windows".into())
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    #[repr(C)]
    struct Margins {
        left: i32,
        right: i32,
        top: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct AccentPolicy {
        state: i32,
        flags: i32,
        color: u32,
        animation: i32,
    }
    #[repr(C)]
    struct CompositionData {
        attribute: i32,
        data: *mut c_void,
        size: usize,
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            attribute: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
        fn DwmExtendFrameIntoClientArea(hwnd: *mut c_void, margins: *const Margins) -> i32;
        fn DwmIsCompositionEnabled(enabled: *mut i32) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {

        fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, flags: u32) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *const c_void;
    }
    // This API is intentionally resolved at runtime because SDK import libraries
    // do not consistently include the undocumented Win32 acrylic entry point.
    unsafe fn set_composition(hwnd: *mut c_void, data: *mut CompositionData) -> i32 {
        let name: Vec<u16> = "user32.dll\0".encode_utf16().collect();
        let module = unsafe { GetModuleHandleW(name.as_ptr()) };
        if module.is_null() {
            return 0;
        }
        let address =
            unsafe { GetProcAddress(module, c"SetWindowCompositionAttribute".as_ptr() as _) };
        if address.is_null() {
            return 0;
        }
        let function: unsafe extern "system" fn(*mut c_void, *mut CompositionData) -> i32 =
            unsafe { std::mem::transmute(address) };
        unsafe { function(hwnd, data) }
    }
    #[repr(C)]
    struct HighContrast {
        size: u32,
        flags: u32,
        scheme: *mut u16,
    }
    unsafe fn attribute(hwnd: *mut c_void, key: u32, value: i32) -> Result<(), String> {
        let result = unsafe { DwmSetWindowAttribute(hwnd, key, &value as *const _ as _, 4) };
        if result < 0 {
            Err(format!(
                "DWM attribute {key} failed (0x{:08x})",
                result as u32
            ))
        } else {
            Ok(())
        }
    }
    pub fn apply(window: &Window, backdrop: Backdrop, theme: Theme) -> Result<(), String> {
        let handle = HasWindowHandle::window_handle(window).map_err(|e| e.to_string())?;
        let RawWindowHandle::Win32(raw) = handle.as_raw() else {
            return Err("No Win32 window handle".into());
        };
        let hwnd = raw.hwnd.get() as *mut c_void;
        unsafe {
            // Clear both material paths before switching to prevent stale composition.
            let mut policy = AccentPolicy {
                state: 0,
                flags: 0,
                color: 0,
                animation: 0,
            };
            let mut data = CompositionData {
                attribute: 19,
                data: &mut policy as *mut _ as _,
                size: std::mem::size_of::<AccentPolicy>(),
            };
            set_composition(hwnd, &mut data);
            let _ = attribute(hwnd, 38, 1);
            let _ = attribute(hwnd, 1029, 0); // Windows 11 21H2 Mica compatibility.
            let zero = Margins {
                left: 0,
                right: 0,
                top: 0,
                bottom: 0,
            };
            DwmExtendFrameIntoClientArea(hwnd, &zero);
            if backdrop == Backdrop::Solid {
                return Ok(());
            }
            let mut enabled = 0;
            if DwmIsCompositionEnabled(&mut enabled) < 0 || enabled == 0 {
                return Err("Desktop composition is disabled".into());
            }
            let mut high = HighContrast {
                size: std::mem::size_of::<HighContrast>() as u32,
                flags: 0,
                scheme: std::ptr::null_mut(),
            };
            if SystemParametersInfoW(0x42, high.size, &mut high as *mut _ as _, 0) != 0
                && high.flags & 1 != 0
            {
                return Err("High contrast mode requires an opaque background".into());
            }
            let _ = attribute(
                hwnd,
                20,
                if theme.background == Theme::DARK.background {
                    1
                } else {
                    0
                },
            );
            if backdrop != Backdrop::ThinAcrylic {
                let kind = match backdrop {
                    Backdrop::Mica => 2,
                    Backdrop::MicaAlt => 4,
                    _ => 3,
                };
                if attribute(hwnd, 38, kind).is_ok() {
                    let margins = Margins {
                        left: -1,
                        right: -1,
                        top: -1,
                        bottom: -1,
                    };
                    if DwmExtendFrameIntoClientArea(hwnd, &margins) >= 0 {
                        return Ok(());
                    }
                    let _ = attribute(hwnd, 38, 1);
                }
                if backdrop == Backdrop::Mica {
                    attribute(hwnd, 1029, 1)?;
                    return Ok(());
                }
                if backdrop == Backdrop::MicaAlt {
                    return Err("Mica Alt requires Windows 11 22H2 or later".into());
                }
            }
            // Win32 acrylic uses ABGR, with a lower tint alpha for thin acrylic.
            policy = AccentPolicy {
                state: 4,
                flags: 2,
                color: acrylic_color(theme.background, backdrop == Backdrop::ThinAcrylic),
                animation: 0,
            };
            data.data = &mut policy as *mut _ as _;
            if set_composition(hwnd, &mut data) == 0 {
                return Err("Win32 acrylic is unsupported or disabled".into());
            }
            Ok(())
        }
    }
}

#[cfg(any(target_os = "windows", test))]
fn acrylic_color(rgba: u32, thin: bool) -> u32 {
    let rgb = rgba >> 8;
    let alpha = if thin { 0x28 } else { 0xb3 };
    (alpha << 24) | ((rgb & 255) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 255)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn win32_acrylic_uses_abgr_and_distinct_tint() {
        assert_eq!(acrylic_color(0x123456ff, false), 0xb3563412);
        assert_eq!(acrylic_color(0x123456ff, true), 0x28563412);
    }
    #[test]
    fn acrylic_brush_retains_opaque_fallback() {
        for theme in [Theme::LIGHT, Theme::DARK] {
            let thin = AcrylicBrush::new(theme, true);
            let regular = AcrylicBrush::new(theme, false);
            assert_eq!(thin.fallback, theme.background);
            assert!((thin.tint & 255) < (regular.tint & 255));
        }
    }
}
