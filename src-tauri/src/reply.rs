use crate::models::ToolKind;
use crate::win32;

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::thread;
    use std::time::Duration;
    use windows::Win32::Foundation::{HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
        VK_CONTROL, VK_RETURN, VK_V,
    };

    const CF_UNICODETEXT: u32 = 13;

    fn read_clipboard_text() -> Option<String> {
        unsafe {
            if OpenClipboard(None).is_err() {
                return None;
            }
            let result = (|| {
                let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
                let ptr = GlobalLock(HGLOBAL(handle.0)) as *const u16;
                if ptr.is_null() {
                    return None;
                }
                let mut len = 0usize;
                while *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                let text = OsString::from_wide(slice).to_string_lossy().into_owned();
                let _ = GlobalUnlock(HGLOBAL(handle.0));
                Some(text)
            })();
            let _ = CloseClipboard();
            result
        }
    }

    fn write_clipboard_text(text: &str) -> Result<(), String> {
        let wide: Vec<u16> = OsString::from(text)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let bytes = wide.len() * std::mem::size_of::<u16>();

        unsafe {
            let mut opened = false;
            for _ in 0..5 {
                if OpenClipboard(None).is_ok() {
                    opened = true;
                    break;
                }
                thread::sleep(Duration::from_millis(25));
            }
            if !opened {
                return Err("无法访问系统剪贴板".into());
            }
            let res = (|| {
                let _ = EmptyClipboard();
                let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes).map_err(|e| e.to_string())?;
                let ptr = GlobalLock(hmem) as *mut u16;
                if ptr.is_null() {
                    return Err("分配剪贴板内存失败".into());
                }
                std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
                let _ = GlobalUnlock(hmem);
                SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0)).map_err(|e| e.to_string())?;
                Ok(())
            })();
            let _ = CloseClipboard();
            res
        }
    }

    fn key_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if key_up { KEYEVENTF_KEYUP } else { Default::default() },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn send_ctrl_v(auto_enter: bool) {
        let paste = [
            key_input(VK_CONTROL, false),
            key_input(VK_V, false),
            key_input(VK_V, true),
            key_input(VK_CONTROL, true),
        ];
        unsafe {
            SendInput(&paste, std::mem::size_of::<INPUT>() as i32);
        }
        if auto_enter {
            thread::sleep(Duration::from_millis(90));
            let enter = [key_input(VK_RETURN, false), key_input(VK_RETURN, true)];
            unsafe {
                SendInput(&enter, std::mem::size_of::<INPUT>() as i32);
            }
        }
    }

    pub fn send_via_window_paste(
        tool: &ToolKind,
        cwd: Option<&str>,
        pid: Option<u32>,
        window_hint: Option<&str>,
        text: &str,
        auto_enter: bool,
    ) -> Result<String, String> {
        let prev_clip = read_clipboard_text();
        write_clipboard_text(text)?;

        let focused = win32::focus_tool_window(tool, cwd, pid, window_hint);
        if !focused {
            if let Some(old) = prev_clip {
                let _ = write_clipboard_text(&old);
            }
            return Err("未找到目标 AI 窗口，请确认对应软件已打开".into());
        }

        thread::sleep(Duration::from_millis(180));
        send_ctrl_v(auto_enter);

        if let Some(old) = prev_clip {
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(320));
                let _ = write_clipboard_text(&old);
            });
        }

        Ok(if auto_enter {
            "已切窗粘贴并回车发送".into()
        } else {
            "已切窗粘贴至输入框（等待你按回车确认）".into()
        })
    }

    pub fn open_windows_notification_settings() {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", "ms-settings:notifications"])
            .creation_flags(0x0800_0000)
            .spawn();
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn send_via_window_paste(
        _: &ToolKind,
        _: Option<&str>,
        _: Option<u32>,
        _: Option<&str>,
        _: &str,
        _: bool,
    ) -> Result<String, String> {
        Err("当前仅支持 Windows 切窗粘贴投递".into())
    }
    pub fn open_windows_notification_settings() {}
}

pub use imp::{open_windows_notification_settings, send_via_window_paste};
