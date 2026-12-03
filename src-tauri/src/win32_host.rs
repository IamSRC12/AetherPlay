use std::process::Command;

/// Manages the dedicated Win32 child HWND for zero-copy D3D11VA/DXVA2 presentation
/// underneath Tauri v2's transparent WebView2 surface, plus Windows 11 Mica/Acrylic DWM hooks.
#[cfg(windows)]
pub mod platform {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    use tauri::WebviewWindow;
    use windows::core::w;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWM_SYSTEMBACKDROP_TYPE, DWMSBT_AUTO, DWMSBT_MAINWINDOW, DWMSBT_NONE,
    };
    use windows::Win32::Graphics::Gdi::{CreateSolidBrush, HBRUSH};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, GetClientRect, RegisterClassW, SetWindowPos, ShowWindow,
        HWND_BOTTOM, SWP_NOACTIVATE, SW_HIDE, SW_SHOWNA, WNDCLASSW, WS_CHILD, WS_CLIPSIBLINGS,
        WS_DISABLED, WS_EX_NOPARENTNOTIFY, WS_EX_TRANSPARENT,
    };

    unsafe extern "system" fn video_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub fn parent_hwnd_from_webview(win: &WebviewWindow) -> Option<isize> {
        let handle = win.window_handle().ok()?;
        match handle.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
            _ => None,
        }
    }

    /// Creates a child HWND positioned at HWND_BOTTOM under WebView2 so libmpv's
    /// IDXGISwapChain3 flip-model swapchain renders directly without CPU readback.
    pub fn create_video_child_hwnd(parent_raw: isize) -> Result<isize, String> {
        unsafe {
            let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
            let class_name = w!("AetherPlayVideoSurface");
            let bg_brush: HBRUSH = CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x000B_0909));

            let wc = WNDCLASSW {
                lpfnWndProc: Some(video_wnd_proc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                hbrBackground: bg_brush,
                ..Default::default()
            };
            RegisterClassW(&wc);

            let parent = HWND(parent_raw as *mut c_void);
            let mut rc = RECT::default();
            let _ = GetClientRect(parent, &mut rc);

            let child = CreateWindowExW(
                WS_EX_TRANSPARENT | WS_EX_NOPARENTNOTIFY,
                class_name,
                w!("AetherPlayD3D11Host"),
                WS_CHILD | WS_CLIPSIBLINGS | WS_DISABLED,
                0,
                0,
                (rc.right - rc.left).max(1),
                (rc.bottom - rc.top).max(1),
                parent,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW: {e}"))?;

            let _ = SetWindowPos(
                child,
                HWND_BOTTOM,
                0,
                0,
                (rc.right - rc.left).max(1),
                (rc.bottom - rc.top).max(1),
                SWP_NOACTIVATE,
            );

            Ok(child.0 as isize)
        }
    }

    pub fn set_video_child_visible(parent_raw: isize, child_raw: isize, visible: bool) {
        if child_raw == 0 {
            return;
        }
        unsafe {
            let child = HWND(child_raw as *mut c_void);
            if visible {
                resize_video_child_hwnd(parent_raw, child_raw);
                let _ = ShowWindow(child, SW_SHOWNA);
            } else {
                let _ = ShowWindow(child, SW_HIDE);
            }
        }
    }

    pub fn resize_video_child_hwnd(parent_raw: isize, child_raw: isize) {
        if parent_raw == 0 || child_raw == 0 {
            return;
        }
        unsafe {
            let parent = HWND(parent_raw as *mut c_void);
            let child = HWND(child_raw as *mut c_void);
            let mut rc = RECT::default();
            if GetClientRect(parent, &mut rc).is_ok() {
                let _ = SetWindowPos(
                    child,
                    HWND_BOTTOM,
                    0,
                    0,
                    (rc.right - rc.left).max(1),
                    (rc.bottom - rc.top).max(1),
                    SWP_NOACTIVATE,
                );
            }
        }
    }

    pub fn apply_win11_backdrop(parent_raw: isize, mode: &str) {
        if parent_raw == 0 {
            return;
        }
        unsafe {
            let hwnd = HWND(parent_raw as *mut c_void);
            let dark: i32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );

            let backdrop: DWM_SYSTEMBACKDROP_TYPE = match mode {
                "mica" => DWMSBT_MAINWINDOW,
                "none" => DWMSBT_NONE,
                _ => DWMSBT_AUTO,
            };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop as *const DWM_SYSTEMBACKDROP_TYPE as *const c_void,
                std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
            );
        }
    }
}

#[cfg(not(windows))]
pub mod platform {
    use tauri::WebviewWindow;
    pub fn parent_hwnd_from_webview(_win: &WebviewWindow) -> Option<isize> {
        None
    }
    pub fn create_video_child_hwnd(_parent_raw: isize) -> Result<isize, String> {
        Ok(0)
    }
    pub fn resize_video_child_hwnd(_parent_raw: isize, _child_raw: isize) {}
    pub fn set_video_child_visible(_parent_raw: isize, _child_raw: isize, _visible: bool) {}
    pub fn apply_win11_backdrop(_parent_raw: isize, _mode: &str) {}
}

pub fn open_file_location_in_explorer(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .args(["/select,", path])
            .spawn()
            .map_err(|e| format!("explorer launch failed: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("Explorer reveal is Windows-only".into())
    }
}

pub fn trigger_windows_shutdown() -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("shutdown.exe")
            .args(["/s", "/t", "15", "/c", "AetherPlay sleep timer completed"])
            .spawn()
            .map_err(|e| format!("shutdown failed: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Shutdown trigger is Windows-only".into())
    }
}
