use chrono::Utc;
use filetime::FileTime;
use rand::Rng;
use std::path::Path;

use crate::error::AnonymizeError;

pub fn randomize_timestamps(path: &Path) -> Result<(), AnonymizeError> {
    let mut rng = rand::thread_rng();
    let now = Utc::now().timestamp();

    // Random time within the past 365 days
    let random_mtime = now - rng.gen_range(86400..365 * 86400);
    let random_atime = now - rng.gen_range(86400..365 * 86400);

    let mtime = FileTime::from_unix_time(random_mtime, rng.gen_range(0..999_999_999));
    let atime = FileTime::from_unix_time(random_atime, rng.gen_range(0..999_999_999));

    filetime::set_file_times(path, atime, mtime)?;

    // On Windows, also try to modify creation time
    #[cfg(target_os = "windows")]
    {
        let random_ctime = now - rng.gen_range(86400..730 * 86400);
        let ctime = FileTime::from_unix_time(random_ctime, rng.gen_range(0..999_999_999));
        // Use Windows-specific API to set creation time
        set_creation_time_windows(path, ctime)?;
    }

    Ok(())
}

#[cfg(target_os = "windows")]
fn set_creation_time_windows(path: &Path, ctime: FileTime) -> Result<(), AnonymizeError> {
    use std::os::windows::prelude::*;
    use std::fs::OpenOptions;

    let file = OpenOptions::new()
        .write(true)
        .open(path)?;

    let handle = file.as_raw_handle();

    unsafe {
        let ft = windows_filetime_from_unix(ctime.unix_seconds(), ctime.nanoseconds());
        let result = SetFileTime(
            handle as *mut _,
            &ft as *const FILETIME,
            std::ptr::null(),
            std::ptr::null(),
        );
        if result == 0 {
            return Err(AnonymizeError::Io(std::io::Error::last_os_error()));
        }
    }

    Ok(())
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct FILETIME {
    dw_low_date_time: u32,
    dw_high_date_time: u32,
}

#[cfg(target_os = "windows")]
extern "system" {
    fn SetFileTime(
        h_file: *mut std::ffi::c_void,
        lp_creation_time: *const FILETIME,
        lp_last_access_time: *const FILETIME,
        lp_last_write_time: *const FILETIME,
    ) -> i32;
}

#[cfg(target_os = "windows")]
fn windows_filetime_from_unix(secs: i64, nanos: u32) -> FILETIME {
    // Windows FILETIME epoch: 1601-01-01, Unix epoch: 1970-01-01
    // Difference: 11644473600 seconds
    let windows_ticks = ((secs + 11644473600) * 10_000_000) + (nanos as i64 / 100);
    FILETIME {
        dw_low_date_time: windows_ticks as u32,
        dw_high_date_time: (windows_ticks >> 32) as u32,
    }
}
