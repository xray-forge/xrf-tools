/// What the game's process holds of the machine's memory, as the system counts it: its private commit, the pages
/// charged to it alone whether resident or paged out (Task Manager's "Commit size"), which a leak grows whatever the
/// system pages out; the working set Task Manager shows by default rises and falls with paging instead.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameProcessMemory {
  /// Bytes committed to the process alone.
  pub committed: u64,
}

impl GameProcessMemory {
  /// The process's memory now, asked of Windows; why not where it will not say.
  #[cfg(windows)]
  #[expect(unsafe_code, reason = "reads the process's own memory counters through Win32")]
  pub(crate) fn read() -> Result<Self, String> {
    use windows::Win32::System::ProcessStatus::{
      GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    let mut counters: PROCESS_MEMORY_COUNTERS_EX = PROCESS_MEMORY_COUNTERS_EX::default();

    // SAFETY: the current process's pseudo-handle is always valid and needs no closing, and `counters` is a live,
    // writable `PROCESS_MEMORY_COUNTERS_EX` of the size given, which begins with the plain layout the call is typed by.
    unsafe {
      GetProcessMemoryInfo(
        GetCurrentProcess(),
        std::ptr::from_mut(&mut counters).cast::<PROCESS_MEMORY_COUNTERS>(),
        size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
      )
    }
    .map_err(|error| error.to_string())?;

    Ok(Self {
      committed: counters.PrivateUsage as u64,
    })
  }

  /// Never read on these systems.
  #[cfg(not(windows))]
  pub(crate) fn read() -> Result<Self, String> {
    // todo: read the process's private memory on Linux (`/proc/self/status`'s `RssAnon` and `VmSwap`) and macOS
    //  (`task_info`'s `TASK_VM_INFO` `phys_footprint`), so the readout shows it there too.
    Err(String::from("the process's memory is read only on Windows so far"))
  }
}
