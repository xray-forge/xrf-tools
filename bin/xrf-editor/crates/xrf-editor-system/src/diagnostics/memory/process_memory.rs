#![cfg_attr(
  windows,
  expect(unsafe_code, reason = "reads process memory counters through Win32 process handles")
)]

use serde::Serialize;

/// Memory of one process, in bytes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessMemory {
  /// Private commit: memory charged to this process alone, resident or not.
  pub committed: u64,
  /// Working set: physical memory the process occupies, shared pages included.
  pub working_set: u64,
  /// Private working set: resident pages no other process shares, as Task Manager's Memory column shows. Absent before
  /// Windows 10 1809.
  pub private_working_set: Option<u64>,
}

impl ProcessMemory {
  /// Reads one process's memory, or returns `None` when it has exited or cannot be opened.
  #[cfg(windows)]
  pub(crate) fn read(pid: u32) -> Option<Self> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::ProcessStatus::{PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    // SAFETY: plain Win32 call; a failure is returned as an error rather than an invalid handle.
    let handle: HANDLE = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut counters: PROCESS_MEMORY_COUNTERS_EX2 = PROCESS_MEMORY_COUNTERS_EX2::default();

    // An older system may refuse the size of the extended layout, so the previous layout is tried next.
    let read: windows::core::Result<()> =
      Self::read_counters(handle, &mut counters, size_of::<PROCESS_MEMORY_COUNTERS_EX2>())
        .or_else(|_| Self::read_counters(handle, &mut counters, size_of::<PROCESS_MEMORY_COUNTERS_EX>()));

    // SAFETY: `handle` was opened above and is closed exactly once.
    if let Err(error) = unsafe { CloseHandle(handle) } {
      log::warn!("Failed to close the handle of process {pid}: {error}");
    }

    read.ok()?;

    Some(Self::from_counters(&counters))
  }

  /// Returns `None`: only Windows reports these figures.
  #[cfg(not(windows))]
  pub(crate) fn read(_pid: u32) -> Option<Self> {
    None
  }

  /// Converts the counters. A zero private working set means the system did not fill it in.
  #[cfg(windows)]
  pub(super) fn from_counters(counters: &windows::Win32::System::ProcessStatus::PROCESS_MEMORY_COUNTERS_EX2) -> Self {
    Self {
      committed: counters.PrivateUsage as u64,
      working_set: counters.WorkingSetSize as u64,
      private_working_set: Some(counters.PrivateWorkingSetSize as u64).filter(|bytes| *bytes > 0),
    }
  }

  /// Fills the leading `size` bytes of `counters`; the size selects the layout.
  #[cfg(windows)]
  fn read_counters(
    handle: windows::Win32::Foundation::HANDLE,
    counters: &mut windows::Win32::System::ProcessStatus::PROCESS_MEMORY_COUNTERS_EX2,
    size: usize,
  ) -> windows::core::Result<()> {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};

    // SAFETY: `counters` is a live `PROCESS_MEMORY_COUNTERS_EX2` and `size` never exceeds it.
    unsafe {
      GetProcessMemoryInfo(
        handle,
        std::ptr::from_mut(counters).cast::<PROCESS_MEMORY_COUNTERS>(),
        size as u32,
      )
    }
  }
}
