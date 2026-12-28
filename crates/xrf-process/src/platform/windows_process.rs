#![expect(unsafe_code, reason = "asks Win32 about a process through a handle to it")]

use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows::Win32::Foundation::{ERROR_INVALID_PARAMETER, HANDLE, WAIT_TIMEOUT};
use windows::Win32::System::ProcessStatus::{
  GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
};
use windows::Win32::System::Threading::{
  OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
  QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows::core::{Owned, PWSTR, Result as WindowsResult};

use crate::platform::windows_error::WindowsError;
use crate::process_memory::ProcessMemory;

/// Processes as Windows describes them through handles.
pub(crate) struct PlatformProcess;

impl PlatformProcess {
  /// Longest executable path the system returns, in UTF-16 units.
  const LONGEST_PATH: usize = 32_768;

  pub(crate) fn read_memory(id: u32) -> io::Result<Option<ProcessMemory>> {
    let Some(handle) = Self::open_running(id)? else {
      return Ok(None);
    };
    let mut counters: PROCESS_MEMORY_COUNTERS_EX2 = PROCESS_MEMORY_COUNTERS_EX2::default();

    // An older system may refuse the size of the extended layout, so the previous layout is tried next.
    Self::read_counters(*handle, &mut counters, size_of::<PROCESS_MEMORY_COUNTERS_EX2>())
      .or_else(|_| Self::read_counters(*handle, &mut counters, size_of::<PROCESS_MEMORY_COUNTERS_EX>()))
      .map_err(WindowsError::convert)?;

    Ok(Some(Self::convert_counters(&counters)))
  }

  pub(crate) fn find_executable(id: u32) -> io::Result<Option<PathBuf>> {
    let Some(handle) = Self::open_running(id)? else {
      return Ok(None);
    };
    let mut path: Vec<u16> = vec![0; Self::LONGEST_PATH];
    let mut length: u32 = u32::try_from(path.len()).unwrap_or(u32::MAX);

    // SAFETY: `path` holds `length` UTF-16 units for the call to fill, and the call writes back how many it did.
    unsafe { QueryFullProcessImageNameW(*handle, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &raw mut length) }
      .map_err(WindowsError::convert)?;
    path.truncate(usize::try_from(length).unwrap_or(0));

    Ok(Some(PathBuf::from(OsString::from_wide(&path))))
  }

  /// Converts the counters. A zero private working set means the system did not fill it in.
  pub(crate) fn convert_counters(counters: &PROCESS_MEMORY_COUNTERS_EX2) -> ProcessMemory {
    ProcessMemory {
      committed: counters.PrivateUsage as u64,
      working_set: counters.WorkingSetSize as u64,
      private_working_set: Some(counters.PrivateWorkingSetSize as u64).filter(|bytes| *bytes > 0),
    }
  }

  /// Opens process `id` to ask about it, or returns `None` when it does not run. Dropping the handle closes it.
  fn open_running(id: u32) -> io::Result<Option<Owned<HANDLE>>> {
    let rights: PROCESS_ACCESS_RIGHTS = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
    // SAFETY: a failure is returned as an error rather than an invalid handle, and the opened handle has no other
    // owner.
    let opened: WindowsResult<Owned<HANDLE>> =
      unsafe { OpenProcess(rights, false, id).map(|handle| Owned::new(handle)) };
    let handle: Owned<HANDLE> = match opened {
      Ok(handle) => handle,
      // Windows knows no process by that id.
      Err(error) if error.code() == ERROR_INVALID_PARAMETER.to_hresult() => return Ok(None),
      Err(error) => return Err(WindowsError::convert(error)),
    };

    // An exited process can be opened while anyone holds a handle to it, and its handle is signalled.
    // SAFETY: `handle` was opened with the right to wait on it; a zero timeout only asks whether the process ended.
    let is_running: bool = unsafe { WaitForSingleObject(*handle, 0) } == WAIT_TIMEOUT;

    Ok(is_running.then_some(handle))
  }

  /// Fills the leading `size` bytes of `counters`; the size selects the layout.
  fn read_counters(handle: HANDLE, counters: &mut PROCESS_MEMORY_COUNTERS_EX2, size: usize) -> WindowsResult<()> {
    debug_assert!(size <= size_of::<PROCESS_MEMORY_COUNTERS_EX2>());

    // SAFETY: `counters` is a live `PROCESS_MEMORY_COUNTERS_EX2`, and both callers pass a `size` within it.
    unsafe {
      GetProcessMemoryInfo(
        handle,
        std::ptr::from_mut(counters).cast::<PROCESS_MEMORY_COUNTERS>(),
        size as u32,
      )
    }
  }
}
