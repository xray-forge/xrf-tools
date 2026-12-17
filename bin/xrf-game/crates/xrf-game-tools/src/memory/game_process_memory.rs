use xrf_game_devtools::DevtoolsProcessMemory;

/// Process memory as the system counts it: private commit (Task Manager's "Commit size"), which leaks grow regardless
/// of paging, and private working set (Task Manager's "Memory"), which follows paging. Side by side they tell growth
/// from paging.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameProcessMemory {
  /// Private committed bytes.
  pub(crate) committed: u64,
  /// Private resident bytes; `None` when the system does not report it.
  pub(crate) working_set: Option<u64>,
}

impl GameProcessMemory {
  /// Reads the process memory from Windows, or why not. The private working set needs the second extended counters
  /// form; on older Windows only the commit is read.
  #[cfg(windows)]
  #[expect(unsafe_code, reason = "reads the process's own memory counters through Win32")]
  pub(crate) fn read() -> Result<Self, String> {
    use windows::Win32::System::ProcessStatus::{
      GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    let mut counters: PROCESS_MEMORY_COUNTERS_EX2 = PROCESS_MEMORY_COUNTERS_EX2::default();

    // SAFETY: the current process's pseudo-handle is always valid and needs no closing, and `counters` is a live,
    // writable `PROCESS_MEMORY_COUNTERS_EX2` of the size given,
    // which begins with the plain layout the call is typed by.
    let asked: windows::core::Result<()> = unsafe {
      GetProcessMemoryInfo(
        GetCurrentProcess(),
        std::ptr::from_mut(&mut counters).cast::<PROCESS_MEMORY_COUNTERS>(),
        size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
      )
    };

    if asked.is_ok() {
      // The call writes how much of the counters it filled; an older system may fill the first form alone.
      let is_filled: bool = counters.cb as usize >= size_of::<PROCESS_MEMORY_COUNTERS_EX2>();

      return Ok(Self {
        committed: counters.PrivateUsage as u64,
        working_set: is_filled.then_some(counters.PrivateWorkingSetSize as u64),
      });
    }

    let mut counters: PROCESS_MEMORY_COUNTERS_EX = PROCESS_MEMORY_COUNTERS_EX::default();

    // SAFETY: as above, for a `PROCESS_MEMORY_COUNTERS_EX` of the size given.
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
      working_set: None,
    })
  }

  /// Not available on these systems.
  #[cfg(not(windows))]
  pub(crate) fn read() -> Result<Self, String> {
    // todo: read the process's private memory on Linux (`/proc/self/status`'s `RssAnon` and `VmSwap`) and macOS
    //  (`task_info`'s `TASK_VM_INFO` `phys_footprint`), so the readout shows it there too.
    Err(String::from("the process's memory is read only on Windows so far"))
  }
}

impl From<GameProcessMemory> for DevtoolsProcessMemory {
  fn from(memory: GameProcessMemory) -> Self {
    Self {
      committed: Some(memory.committed),
      working_set: memory.working_set,
    }
  }
}
