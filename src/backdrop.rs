#[derive(Clone, Copy, PartialEq, Eq)]
enum Backdrop {
    Solid,
    Acrylic,
    Mica,
}

#[cfg(windows)]
fn window_backdrop(cc: &eframe::CreationContext<'_>) -> Backdrop {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::{Graphics::Dwm::DwmExtendFrameIntoClientArea, UI::Controls::MARGINS};

    let Ok(handle) = cc.window_handle() else {
        return Backdrop::Solid;
    };
    let RawWindowHandle::Win32(win) = handle.as_raw() else {
        return Backdrop::Solid;
    };
    // Request the material behind the whole client area, not just the native title bar.
    let margins = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };
    // SAFETY: the borrowed HWND is live on the window thread for this synchronous call.
    if unsafe { DwmExtendFrameIntoClientArea(win.hwnd.get() as _, &margins) } < 0 {
        return Backdrop::Solid;
    }
    if window_vibrancy::apply_acrylic(cc, Some((28, 32, 38, 22))).is_ok() {
        Backdrop::Acrylic
    } else if window_vibrancy::apply_mica(cc, Some(true)).is_ok() {
        Backdrop::Mica
    } else {
        Backdrop::Solid
    }
}
