//! Use Windows' resource selector for both the task switcher and caption.
//! The FilmCurve ICO contains different hand-tuned small sizes.
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use tauri::WebviewWindow;
use windows_sys::Win32::{
    Foundation::WAIT_OBJECT_0,
    System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
};
use windows_sys::Win32::{
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
        WindowsAndMessaging::*,
    },
};
pub fn browser_handle(view: tauri::webview::PlatformWebview) -> Option<OwnedHandle> {
    let mut pid = 0;
    // SAFETY: called on the WebView's own thread with a live controller and
    // an initialized out-parameter. A successful OpenProcess transfers one handle.
    unsafe {
        view.controller()
            .CoreWebView2()
            .ok()?
            .BrowserProcessId(&mut pid)
            .ok()?;
        let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        (!process.is_null()).then(|| OwnedHandle::from_raw_handle(process))
    }
}

pub fn browser_stopped(handle: OwnedHandle) -> bool {
    // SAFETY: handle remains owned through this bounded wait after window destruction.
    unsafe { WaitForSingleObject(handle.as_raw_handle(), 4000) == WAIT_OBJECT_0 }
}

pub fn set_icons(window: &WebviewWindow) {
    let Ok(handle) = window.hwnd() else { return };
    let hwnd = handle.0 as *mut _;
    // SAFETY: we use the live window's HWND on its GUI thread. LR_SHARED
    // makes the returned icons module-owned for the lifetime of this process.
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let dpi = GetDpiForWindow(hwnd);
        for (kind, key) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            let side = GetSystemMetricsForDpi(key, dpi);
            let icon = LoadImageW(
                module,
                tauri::utils::platform::WINDOWS_APP_ICON_RESOURCE_ID as usize as *const u16,
                IMAGE_ICON,
                side,
                side,
                LR_SHARED,
            );
            if !icon.is_null() {
                SendMessageW(hwnd, WM_SETICON, kind as usize, icon as isize);
            }
        }
    }
}
