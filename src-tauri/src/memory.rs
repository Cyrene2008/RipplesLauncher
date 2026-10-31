use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryStatus {
    pub total_mb: u64,
    pub available_mb: u64,
    pub recommended_mb: u64,
}

pub fn prepare_memory() -> Result<MemoryStatus, String> {
    trim_current_working_set();
    std::thread::sleep(std::time::Duration::from_millis(160));
    let (total_mb, available_mb) = memory_status()?;
    let recommended_mb = recommend(total_mb, available_mb);
    Ok(MemoryStatus {
        total_mb,
        available_mb,
        recommended_mb,
    })
}

fn recommend(total_mb: u64, available_mb: u64) -> u64 {
    if total_mb == 0 {
        return 4096;
    }
    let headroom = available_mb.saturating_sub(1536);
    let cap = ((total_mb as f64) * 0.6).round() as u64;
    let floor = 1024.min(total_mb);
    headroom.clamp(floor, cap.max(floor)).min(32_768)
}

#[cfg(windows)]
fn memory_status() -> Result<(u64, u64), String> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 {
        return Err("人家没有读到这台电脑的内存情况……".to_string());
    }
    let total_mb = status.ullTotalPhys / 1024 / 1024;
    let available_mb = status.ullAvailPhys / 1024 / 1024;
    Ok((total_mb, available_mb))
}

#[cfg(windows)]
fn trim_current_working_set() {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    unsafe {
        let process = GetCurrentProcess();
        let _ = SetProcessWorkingSetSize(process, usize::MAX, usize::MAX);
    }
}

#[cfg(not(windows))]
fn memory_status() -> Result<(u64, u64), String> {
    Ok((0, 0))
}

#[cfg(not(windows))]
fn trim_current_working_set() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recommends_within_bounds() {
        assert_eq!(recommend(0, 0), 4096);
        assert!(recommend(16_384, 8_192) >= 1024);
        assert!(recommend(16_384, 8_192) <= 9_830);
        assert_eq!(recommend(8_192, 100_000), 4_915);
    }
}
