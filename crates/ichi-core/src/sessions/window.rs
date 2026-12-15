//! "Zum Spiel wechseln" (ADR-0007): the visible top-level window without owner of a session process;
//! `SW_RESTORE` if minimized, then `SetForegroundWindow`, exactly once. No other focus API (ADR-0001).

pub trait WindowFocus: Send + Sync {
    /// `true` if a window of `pids` was found and brought to the foreground.
    fn focus(&self, pids: &[u32]) -> bool;
}

pub struct SystemWindows;

/// ICHI's own window (second start, game end): `SW_RESTORE` if minimized, then one plain `SetForegroundWindow`.
/// `false` if Windows refused; the caller flashes the taskbar. No input simulation (ADR-0001, ADR-0007).
#[cfg(windows)]
pub fn bring_to_front(hwnd: isize) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
    // SAFETY: plain Win32 calls on a handle value; an invalid handle only makes them fail.
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd) != 0
    }
}

#[cfg(windows)]
impl WindowFocus for SystemWindows {
    fn focus(&self, pids: &[u32]) -> bool {
        use windows_sys::core::BOOL;
        use windows_sys::Win32::Foundation::{HWND, LPARAM};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
            SetForegroundWindow, ShowWindow, GW_OWNER, SW_RESTORE,
        };
        struct Search<'a> {
            pids: &'a [u32],
            found: HWND,
        }
        unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
            // SAFETY: lparam is the `Search` passed to EnumWindows below, alive for the whole call.
            let s = unsafe { &mut *(lparam as *mut Search) };
            let mut pid = 0u32;
            // SAFETY: hwnd comes from EnumWindows; pid is a valid out pointer.
            let main = unsafe {
                GetWindowThreadProcessId(hwnd, &mut pid);
                s.pids.contains(&pid)
                    && IsWindowVisible(hwnd) != 0
                    && GetWindow(hwnd, GW_OWNER).is_null()
            };
            if main {
                s.found = hwnd;
                return 0; // stop: first match in Z order
            }
            1
        }
        let mut s = Search {
            pids,
            found: std::ptr::null_mut(),
        };
        // SAFETY: the callback only touches `s`, which outlives the call.
        unsafe {
            EnumWindows(Some(visit), &mut s as *mut Search as LPARAM);
            if s.found.is_null() {
                return false;
            }
            if IsIconic(s.found) != 0 {
                ShowWindow(s.found, SW_RESTORE);
            }
            SetForegroundWindow(s.found) != 0
        }
    }
}

#[cfg(not(windows))]
impl WindowFocus for SystemWindows {
    fn focus(&self, _pids: &[u32]) -> bool {
        false
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// No window belongs to a non-existent PID: nothing is shown or focused.
    #[test]
    fn unknown_pid_has_no_window() {
        assert!(!SystemWindows.focus(&[u32::MAX - 3]));
        assert!(!SystemWindows.focus(&[]));
    }

    /// A refused or impossible activation reports `false`, so the caller falls back to the taskbar hint.
    #[test]
    fn bring_to_front_without_window_reports_refusal() {
        assert!(!bring_to_front(0));
    }
}
