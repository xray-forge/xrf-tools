#![expect(
  unsafe_code,
  reason = "ends the process through the system, since the standard library's exit runs destructors that can hang"
)]

/// Process of the game, as the system ends it.
pub struct PlatformProcess;

impl PlatformProcess {
  /// Ends the process at once with exit `code`, running no destructor and no exit handler.
  ///
  /// It is for a process whose threads are stuck: `std::process::exit` can wait on them forever. Flush the log first.
  pub fn terminate(code: u8) -> ! {
    #[cfg(unix)]
    // SAFETY: `_exit` takes any code, reads no memory of the process and never returns.
    unsafe {
      libc::_exit(i32::from(code))
    }

    #[cfg(windows)]
    {
      use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};

      // SAFETY: the pseudo handle of the current process is always valid and needs no closing.
      let _ = unsafe { TerminateProcess(GetCurrentProcess(), u32::from(code)) };

      std::process::abort()
    }
  }
}
