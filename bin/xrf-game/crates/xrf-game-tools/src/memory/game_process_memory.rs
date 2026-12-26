use xrf_game_devtools::DevtoolsProcessMemory;

/// Process memory as the system counts it.
///
/// On Windows these are the private commit (Task Manager's "Commit size"), which leaks grow regardless of paging, and
/// the private working set (its "Memory"), which follows paging. On macOS it is only the physical footprint (Activity
/// Monitor's "Memory"), which leaks also grow, because it counts compressed and swapped pages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameProcessMemory {
  /// Private committed bytes; the physical footprint on macOS.
  pub(crate) committed: u64,
  /// Private resident bytes; `None` when the system does not report it.
  pub(crate) working_set: Option<u64>,
}

impl GameProcessMemory {
  /// Reads the process memory from Windows.
  ///
  /// The private working set needs the second extended counters form; older Windows reports only the commit.
  ///
  /// # Errors
  ///
  /// Returns the system's reason when the counters cannot be read.
  #[cfg(windows)]
  #[expect(unsafe_code, reason = "reads the process's own memory counters through Win32")]
  pub(crate) fn read() -> Result<Self, String> {
    use windows::Win32::System::ProcessStatus::{
      GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    let mut counters: PROCESS_MEMORY_COUNTERS_EX2 = PROCESS_MEMORY_COUNTERS_EX2::default();

    // SAFETY: the current process's pseudo-handle is always valid and needs no closing, and `counters` is a live,
    // writable `PROCESS_MEMORY_COUNTERS_EX2` of the size given, which begins with the plain layout the call is typed
    // by.
    let asked: windows::core::Result<()> = unsafe {
      GetProcessMemoryInfo(
        GetCurrentProcess(),
        std::ptr::from_mut(&mut counters).cast::<PROCESS_MEMORY_COUNTERS>(),
        size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
      )
    };

    if asked.is_ok() {
      // The call writes the size it filled; an older system may fill only the first form.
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

  /// Reads the process's physical footprint from macOS.
  ///
  /// The working set stays unread, because macOS's resident size also counts shared pages and is no part of the
  /// footprint.
  ///
  /// # Errors
  ///
  /// Returns the system's reason when the usage cannot be read.
  #[cfg(target_os = "macos")]
  #[expect(unsafe_code, reason = "reads the process's own resource usage through libproc")]
  pub(crate) fn read() -> Result<Self, String> {
    let id: libc::c_int = libc::c_int::try_from(std::process::id()).map_err(|error| error.to_string())?;
    let mut usage: std::mem::MaybeUninit<libc::rusage_info_v0> = std::mem::MaybeUninit::zeroed();

    // SAFETY: `usage` is live and writable, and of the layout the version passed names, which the call writes no
    // further than.
    let status: libc::c_int = unsafe {
      libc::proc_pid_rusage(
        id,
        libc::RUSAGE_INFO_V0,
        usage.as_mut_ptr().cast::<libc::rusage_info_t>(),
      )
    };

    if status != 0 {
      return Err(std::io::Error::last_os_error().to_string());
    }

    // SAFETY: every field is an integer or bytes, for which both the initial zeros and any written value are valid.
    let usage: libc::rusage_info_v0 = unsafe { usage.assume_init() };

    Ok(Self {
      committed: usage.ri_phys_footprint,
      working_set: None,
    })
  }

  /// Returns an error, because these systems have no reader yet.
  #[cfg(not(any(windows, target_os = "macos")))]
  pub(crate) fn read() -> Result<Self, String> {
    // todo: read the process's private memory on Linux (`/proc/self/status`'s `RssAnon` and `VmSwap`), so the readout
    //  shows it there too.
    Err(String::from(
      "the process's memory is read only on Windows and macOS so far",
    ))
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
