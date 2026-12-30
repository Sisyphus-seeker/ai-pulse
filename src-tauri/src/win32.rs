use crate::models::ToolKind;
use tauri::WebviewWindow;

#[cfg(windows)]
mod imp {
    use super::*;
    use std::collections::HashMap;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::Path;
    use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM};
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, BringWindowToTop, EnumWindows, GetForegroundWindow,
        GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
        IsIconic, IsWindowVisible, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
        ShowWindow, ASFW_ANY, GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_SHOWWINDOW, SW_RESTORE, SW_SHOWNOACTIVATE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };

    fn get_window_title(hwnd: HWND) -> String {
        unsafe {
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let written = GetWindowTextW(hwnd, &mut buf);
            OsString::from_wide(&buf[..written as usize])
                .to_string_lossy()
                .to_string()
        }
    }

    fn get_process_exe_name(pid: u32) -> String {
        unsafe {
            let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
                return String::new();
            };
            let mut buf = vec![0u16; 512];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                windows::core::PWSTR(buf.as_mut_ptr()),
                &mut size,
            );
            let _ = windows::Win32::Foundation::CloseHandle(handle);
            if ok.is_err() || size == 0 {
                return String::new();
            }
            let full = OsString::from_wide(&buf[..size as usize])
                .to_string_lossy()
                .to_string();
            Path::new(&full)
                .file_name()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default()
        }
    }

    fn tool_keywords(tool: &ToolKind) -> &'static [&'static str] {
        match tool {
            ToolKind::Codex => &["codex", "windowsterminal", "pwsh", "powershell", "cmd"],
            ToolKind::Antigravity => &["antigravity", "gemini", "code"],
            ToolKind::Workbuddy => &["workbuddy", "codebuddy"],
            ToolKind::DeepseekHarness => &["deepseek", "dsh", "harness", "electron"],
            ToolKind::ClaudeCode => &["claude", "windowsterminal", "pwsh", "code"],
            ToolKind::Cursor => &["cursor"],
            ToolKind::GeminiCli => &["gemini", "windowsterminal", "pwsh", "code"],
            ToolKind::Opencode => &["opencode", "windowsterminal", "pwsh", "code"],
            ToolKind::Custom => &["windowsterminal", "code", "pwsh"],
        }
    }

    fn score_window(
        pid: u32,
        exe: &str,
        title: &str,
        tool: &ToolKind,
        cwd: Option<&str>,
        target_pid: Option<u32>,
        window_hint: Option<&str>,
    ) -> i32 {
        let title_l = title.to_lowercase();
        if title_l.contains("ai pulse") {
            return -1000;
        }
        let mut score = 0;
        if let Some(tpid) = target_pid {
            if tpid > 0 && tpid == pid {
                score += 120;
            }
        }
        if let Some(hint) = window_hint {
            let h = hint.trim().to_lowercase();
            if !h.is_empty() && (title_l.contains(&h) || exe.contains(&h)) {
                score += 70;
            }
        }
        if let Some(dir) = cwd {
            if let Some(folder) = Path::new(dir).file_name().and_then(|s| s.to_str()) {
                let f = folder.to_lowercase();
                if !f.is_empty() && title_l.contains(&f) {
                    score += 60;
                }
            }
        }
        for (idx, kw) in tool_keywords(tool).iter().enumerate() {
            if exe.contains(kw) || title_l.contains(kw) {
                score += if idx == 0 { 55 } else { 30 };
                break;
            }
        }
        score
    }

    pub fn apply_dark_rounded_frame(window: &WebviewWindow) {
        if let Ok(hwnd_raw) = window.hwnd() {
            let hwnd = HWND(hwnd_raw.0);
            unsafe {
                let dark: BOOL = BOOL(1);
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &dark as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<BOOL>() as u32,
                );
                let corner = DWMWCP_ROUND;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &corner as *const _ as *const std::ffi::c_void,
                    std::mem::size_of_val(&corner) as u32,
                );
                // Subtle dark slate border (COLORREF 0x00BBGGRR = #1E293B)
                let border: u32 = 0x003B_291E;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_BORDER_COLOR,
                    &border as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
            }
        }
    }

    pub fn set_no_activate(window: &WebviewWindow, no_activate: bool) {
        if let Ok(hwnd_raw) = window.hwnd() {
            let hwnd = HWND(hwnd_raw.0);
            unsafe {
                let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                let flag = WS_EX_NOACTIVATE.0 as isize;
                let new_ex = if no_activate {
                    ex | flag | (WS_EX_TOOLWINDOW.0 as isize)
                } else {
                    (ex & !flag) | (WS_EX_TOOLWINDOW.0 as isize)
                };
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);
            }
        }
    }

    pub fn mark_no_activate_toolwindow(window: &WebviewWindow) {
        set_no_activate(window, true);
    }

    pub fn show_without_focus(window: &WebviewWindow) {
        if let Ok(hwnd_raw) = window.hwnd() {
            let hwnd = HWND(hwnd_raw.0);
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                );
            }
        } else {
            let _ = window.show();
        }
    }

    pub fn is_tool_foreground(
        tool: &ToolKind,
        cwd: Option<&str>,
        target_pid: Option<u32>,
        window_hint: Option<&str>,
    ) -> bool {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return false;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let exe = get_process_exe_name(pid);
            let title = get_window_title(hwnd);
            score_window(pid, &exe, &title, tool, cwd, target_pid, window_hint) >= 55
        }
    }

    struct SearchCtx<'a> {
        tool: &'a ToolKind,
        cwd: Option<&'a str>,
        target_pid: Option<u32>,
        window_hint: Option<&'a str>,
        best_hwnd: HWND,
        best_score: i32,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let ctx = &mut *(lparam.0 as *mut SearchCtx);
        let title = get_window_title(hwnd);
        if title.is_empty() {
            return BOOL(1);
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let exe = get_process_exe_name(pid);
        let s = score_window(pid, &exe, &title, ctx.tool, ctx.cwd, ctx.target_pid, ctx.window_hint);
        if s > ctx.best_score {
            ctx.best_score = s;
            ctx.best_hwnd = hwnd;
        }
        BOOL(1)
    }

    pub fn focus_tool_window(
        tool: &ToolKind,
        cwd: Option<&str>,
        target_pid: Option<u32>,
        window_hint: Option<&str>,
    ) -> bool {
        let mut ctx = SearchCtx {
            tool,
            cwd,
            target_pid,
            window_hint,
            best_hwnd: HWND(std::ptr::null_mut()),
            best_score: 25,
        };
        unsafe {
            let _ = EnumWindows(Some(enum_proc), LPARAM(&mut ctx as *mut _ as isize));
            if ctx.best_hwnd.0.is_null() {
                return false;
            }
            if IsIconic(ctx.best_hwnd).as_bool() {
                let _ = ShowWindow(ctx.best_hwnd, SW_RESTORE);
            }
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            let _ = BringWindowToTop(ctx.best_hwnd);
            let _ = SetForegroundWindow(ctx.best_hwnd);
            true
        }
    }

    pub fn is_pid_alive(pid: u32) -> bool {
        if pid == 0 {
            return false;
        }
        unsafe {
            let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
                return false;
            };
            let mut code = 0u32;
            let ok = GetExitCodeProcess(handle, &mut code).is_ok();
            let _ = CloseHandle(handle);
            ok && code == 259 // STILL_ACTIVE
        }
    }

    fn has_visible_window(target_pid: u32) -> bool {
        struct Ctx {
            pid: u32,
            found: bool,
        }
        unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            if !IsWindowVisible(hwnd).as_bool() {
                return BOOL(1);
            }
            let ctx = &mut *(lparam.0 as *mut Ctx);
            let mut p = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut p));
            if p == ctx.pid && GetWindowTextLengthW(hwnd) > 0 {
                ctx.found = true;
                return BOOL(0);
            }
            BOOL(1)
        }
        let mut ctx = Ctx { pid: target_pid, found: false };
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut _ as isize));
        }
        ctx.found
    }

    pub fn find_ancestor_window_pid() -> Option<u32> {
        let mut parent_map: HashMap<u32, u32> = HashMap::new();
        unsafe {
            let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return None;
            };
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    parent_map.insert(entry.th32ProcessID, entry.th32ParentProcessID);
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
        let mut cur = std::process::id();
        let mut fallback = None;
        for _ in 0..8 {
            let Some(&ppid) = parent_map.get(&cur) else {
                break;
            };
            if ppid == 0 || ppid == cur {
                break;
            }
            if fallback.is_none() {
                fallback = Some(ppid);
            }
            if has_visible_window(ppid) {
                return Some(ppid);
            }
            cur = ppid;
        }
        fallback
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn apply_dark_rounded_frame(_window: &WebviewWindow) {}
    pub fn set_no_activate(_window: &WebviewWindow, _no_activate: bool) {}
    pub fn mark_no_activate_toolwindow(_window: &WebviewWindow) {}
    pub fn show_without_focus(window: &WebviewWindow) {
        let _ = window.show();
    }
    pub fn is_tool_foreground(_: &ToolKind, _: Option<&str>, _: Option<u32>, _: Option<&str>) -> bool {
        false
    }
    pub fn focus_tool_window(_: &ToolKind, _: Option<&str>, _: Option<u32>, _: Option<&str>) -> bool {
        false
    }
    pub fn is_pid_alive(_pid: u32) -> bool {
        true
    }
    pub fn find_ancestor_window_pid() -> Option<u32> {
        None
    }
}

pub use imp::{
    apply_dark_rounded_frame, find_ancestor_window_pid, focus_tool_window, is_pid_alive,
    is_tool_foreground, mark_no_activate_toolwindow, set_no_activate, show_without_focus,
};

#[cfg(windows)]
pub fn get_autostart() -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "AIPulse",
        ])
        .creation_flags(0x0800_0000)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(windows)]
pub fn set_autostart(enabled: bool) -> Result<bool, String> {
    use std::os::windows::process::CommandExt;
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = format!("\"{}\"", exe.to_string_lossy());
        let out = std::process::Command::new("reg")
            .args(["add", key, "/v", "AIPulse", "/t", "REG_SZ", "/d", &val, "/f"])
            .creation_flags(0x0800_0000)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        Ok(true)
    } else {
        let _ = std::process::Command::new("reg")
            .args(["delete", key, "/v", "AIPulse", "/f"])
            .creation_flags(0x0800_0000)
            .output();
        Ok(false)
    }
}

#[cfg(not(windows))]
pub fn get_autostart() -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_autostart(_enabled: bool) -> Result<bool, String> {
    Ok(false)
}
