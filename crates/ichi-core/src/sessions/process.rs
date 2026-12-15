//! Process snapshot via ToolHelp32 (ADR-0007). Each process is opened only with
//! `PROCESS_QUERY_LIMITED_INFORMATION` to read exe path and start time; no other access, no intervention
//! (ADR-0001). Processes that cannot be queried are skipped. The list stays in memory and is never logged (E5).
use super::{Proc, ProcessSource};

pub struct SystemProcesses;

#[cfg(windows)]
impl ProcessSource for SystemProcesses {
    fn snapshot(&self) -> Vec<Proc> {
        use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };
        use windows_sys::Win32::System::Threading::{
            GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION,
        };

        let mut pids = Vec::new();
        // SAFETY: plain Win32 calls with owned, correctly sized out-structures; every handle is closed.
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE {
                return Vec::new();
            }
            let mut e: PROCESSENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut ok = Process32FirstW(snap, &mut e);
            while ok != 0 {
                pids.push(e.th32ProcessID);
                ok = Process32NextW(snap, &mut e);
            }
            CloseHandle(snap);
        }

        let mut out = Vec::with_capacity(pids.len());
        for pid in pids.into_iter().filter(|&p| p != 0) {
            // SAFETY: as above; the handle is closed on every path.
            unsafe {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if h.is_null() {
                    continue;
                }
                let mut buf = [0u16; 32_768];
                let mut len = buf.len() as u32;
                let named =
                    QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len)
                        != 0;
                let mut times: [FILETIME; 4] = std::mem::zeroed();
                let [created, exited, kernel, user] = &mut times;
                let timed = GetProcessTimes(h, created, exited, kernel, user) != 0;
                CloseHandle(h);
                if named && timed {
                    let ft = (u64::from(times[0].dwHighDateTime) << 32)
                        | u64::from(times[0].dwLowDateTime);
                    out.push(Proc {
                        pid,
                        // FILETIME: 100 ns since 1601-01-01.
                        start: (ft / 10_000_000) as i64 - 11_644_473_600,
                        exe: String::from_utf16_lossy(&buf[..len as usize]).into(),
                    });
                }
            }
        }
        out
    }
}

#[cfg(not(windows))]
impl ProcessSource for SystemProcesses {
    fn snapshot(&self) -> Vec<Proc> {
        Vec::new()
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// Reads the real snapshot in memory and asserts only on the test's own process (nothing is printed).
    #[test]
    fn snapshot_contains_own_process_with_exe_and_start() {
        let me = std::process::id();
        let exe = std::env::current_exe().unwrap();
        let own: Vec<Proc> = SystemProcesses
            .snapshot()
            .into_iter()
            .filter(|p| p.pid == me)
            .collect();
        assert_eq!(own.len(), 1);
        assert!(crate::domain::path_key(&own[0].exe) == crate::domain::path_key(&exe));
        let now = crate::domain::now_unix();
        assert!(own[0].start <= now && own[0].start > now - 3600);
    }
}
