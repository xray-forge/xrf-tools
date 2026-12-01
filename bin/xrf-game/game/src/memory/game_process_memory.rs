use xrf_game_developer::DeveloperProcessMemory;

/// What the game's process holds of the machine's memory, as the system counts it: its private commit, the pages
/// charged to it alone whether resident or paged out (Task Manager's "Commit size"), which a leak grows whatever the
/// system pages out; and its private working set, those of them resident now (Task Manager's "Memory"), which rises
/// and falls with paging, so the two side by side tell growth from paging.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameProcessMemory {
  /// Bytes committed to the process alone.
  pub committed: u64,
  /// Bytes of the process's own resident in memory; none where the system does not tell it.
  pub working_set: Option<u64>,
}

impl GameProcessMemory {
  /// The process's memory now, asked of Windows; why not where it will not say. The private working set is asked of
  /// the counters' second extended form, which older releases of Windows do not know; where it is refused, or the call
  /// fills only an older form, the commit is read alone.
  #[cfg(windows)]
  #[expect(unsafe_code, reason = "reads the process's own memory counters through Win32")]
  pub(crate) fn read() -> Result<Self, String> {
    use windows::Win32::System::ProcessStatus::{
      GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    let mut counters: PROCESS_MEMORY_COUNTERS_EX2 = PROCESS_MEMORY_COUNTERS_EX2::default();

    // SAFETY: the current process's pseudo-handle is always valid and needs no closing, and `counters` is a live,
    // writable `PROCESS_MEMORY_COUNTERS_EX2` of the size given, which begins with the plain layout the call is typed by.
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

  /// Never read on these systems.
  #[cfg(not(windows))]
  pub(crate) fn read() -> Result<Self, String> {
    // todo: read the process's private memory on Linux (`/proc/self/status`'s `RssAnon` and `VmSwap`) and macOS
    //  (`task_info`'s `TASK_VM_INFO` `phys_footprint`), so the readout shows it there too.
    Err(String::from("the process's memory is read only on Windows so far"))
  }
}

impl From<GameProcessMemory> for DeveloperProcessMemory {
  fn from(memory: GameProcessMemory) -> Self {
    Self {
      committed: Some(memory.committed),
      working_set: memory.working_set,
    }
  }
}
