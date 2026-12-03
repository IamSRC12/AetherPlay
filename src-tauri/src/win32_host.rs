use std::process::Command;

/// Manages the dedicated Win32 video backdrop HWND for zero-copy D3D11VA/DXVA2 presentation
/// synchronized directly behind Tauri v2's transparent WebView2 overlay surface, plus Windows 11 DWM hooks.
#[cfg(windows)]
pub mod platform {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    use tauri::WebviewWindow;
    use windows::core::w;
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND, DWM_SYSTEMBACKDROP_TYPE,
        DWM_WINDOW_CORNER_PREFERENCE, DWMSBT_AUTO, DWMSBT_MAINWINDOW, DWMSBT_NONE,
    };
    use windows::Win32::Graphics::Gdi::{ClientToScreen, CreateSolidBrush, HBRUSH};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetWindowLongW, IsIconic,
        IsWindowVisible, IsZoomed, RegisterClassW, SetWindowPos, ShowWindow, GWL_EXSTYLE,
        HWND_NOTOPMOST, HWND_TOPMOST, MA_NOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SW_HIDE, SW_SHOWNA, WM_MOUSEACTIVATE, WNDCLASSW, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    unsafe extern "system" fn video_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_MOUSEACTIVATE {
            return LRESULT(MA_NOACTIVATE as isize);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub fn parent_hwnd_from_webview(win: &WebviewWindow) -> Option<isize> {
        let handle = win.window_handle().ok()?;
        match handle.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
            _ => None,
        }
    }

    /// Creates an unowned WS_POPUP video surface (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) that sits
    /// directly underneath WebView2 in Windows Z-order so DirectComposition transparency never hides libmpv.
    pub fn create_video_child_hwnd(parent_raw: isize) -> Result<isize, String> {
        unsafe {
            let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
            let class_name = w!("AetherPlayVideoSurface");
            let bg_brush: HBRUSH = CreateSolidBrush(COLORREF(0x0000_0000));

            let wc = WNDCLASSW {
                lpfnWndProc: Some(video_wnd_proc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                hbrBackground: bg_brush,
                ..Default::default()
            };
            RegisterClassW(&wc);

            let parent = HWND(parent_raw as *mut c_void);
            let (px, py, w, h) = client_screen_rect(parent);

            let video_hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name,
                w!("AetherPlayD3D11Host"),
                WS_POPUP | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
                px,
                py,
                w,
                h,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW: {e}"))?;

            apply_corner_preference(video_hwnd, true);
            let _ = SetWindowPos(video_hwnd, parent, px, py, w, h, SWP_NOACTIVATE);

            Ok(video_hwnd.0 as isize)
        }
    }

    unsafe fn client_screen_rect(parent: HWND) -> (i32, i32, i32, i32) {
        let mut rc = RECT::default();
        let _ = GetClientRect(parent, &mut rc);
        let mut pt = POINT {
            x: rc.left,
            y: rc.top,
        };
        let _ = ClientToScreen(parent, &mut pt);
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);
        (pt.x, pt.y, w, h)
    }

    unsafe fn apply_corner_preference(hwnd: HWND, rounded: bool) {
        let pref: DWM_WINDOW_CORNER_PREFERENCE = if rounded {
            DWMWCP_ROUND
        } else {
            DWMWCP_DONOTROUND
        };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &pref as *const DWM_WINDOW_CORNER_PREFERENCE as *const c_void,
            std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
    }

    unsafe fn sync_z_order_and_bounds(parent: HWND, video_hwnd: HWND) {
        let (px, py, w, h) = client_screen_rect(parent);
        let parent_ex = GetWindowLongW(parent, GWL_EXSTYLE);
        let parent_topmost = (parent_ex & (WS_EX_TOPMOST.0 as i32)) != 0;
        let video_ex = GetWindowLongW(video_hwnd, GWL_EXSTYLE);
        let video_topmost = (video_ex & (WS_EX_TOPMOST.0 as i32)) != 0;

        if parent_topmost != video_topmost {
            let band = if parent_topmost {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            };
            let _ = SetWindowPos(
                video_hwnd,
                band,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }

        let is_zoomed = IsZoomed(parent).as_bool();
        apply_corner_preference(video_hwnd, !is_zoomed);

        let _ = SetWindowPos(video_hwnd, parent, px, py, w, h, SWP_NOACTIVATE);
    }

    pub fn set_video_child_visible(
        parent_raw: isize,
        child_raw: isize,
        visible: bool,
        theme_mode: &str,
    ) {
        if parent_raw == 0 || child_raw == 0 {
            return;
        }
        unsafe {
            let parent = HWND(parent_raw as *mut c_void);
            let video_hwnd = HWND(child_raw as *mut c_void);
            if visible {
                // Disable DWM backdrop on parent overlay so transparent WebView2 reveals video_hwnd
                apply_win11_backdrop(parent_raw, "none");
                if IsIconic(parent).as_bool() || !IsWindowVisible(parent).as_bool() {
                    let _ = ShowWindow(video_hwnd, SW_HIDE);
                } else {
                    sync_z_order_and_bounds(parent, video_hwnd);
                    let _ = ShowWindow(video_hwnd, SW_SHOWNA);
                    sync_z_order_and_bounds(parent, video_hwnd);
                }
            } else {
                let _ = ShowWindow(video_hwnd, SW_HIDE);
                apply_win11_backdrop(parent_raw, theme_mode);
            }
        }
    }

    pub fn resize_video_child_hwnd(parent_raw: isize, child_raw: isize, video_active: bool) {
        if parent_raw == 0 || child_raw == 0 {
            return;
        }
        unsafe {
            let parent = HWND(parent_raw as *mut c_void);
            let video_hwnd = HWND(child_raw as *mut c_void);
            if !video_active || IsIconic(parent).as_bool() || !IsWindowVisible(parent).as_bool() {
                if IsWindowVisible(video_hwnd).as_bool() {
                    let _ = ShowWindow(video_hwnd, SW_HIDE);
                }
                return;
            }
            if !IsWindowVisible(video_hwnd).as_bool() {
                let _ = ShowWindow(video_hwnd, SW_SHOWNA);
            }
            sync_z_order_and_bounds(parent, video_hwnd);
        }
    }

    pub fn destroy_video_child_hwnd(child_raw: isize) {
        if child_raw == 0 {
            return;
        }
        unsafe {
            let _ = DestroyWindow(HWND(child_raw as *mut c_void));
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
    pub fn resize_video_child_hwnd(_parent_raw: isize, _child_raw: isize, _video_active: bool) {}
    pub fn set_video_child_visible(
        _parent_raw: isize,
        _child_raw: isize,
        _visible: bool,
        _theme_mode: &str,
    ) {
    }
    pub fn destroy_video_child_hwnd(_child_raw: isize) {}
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
