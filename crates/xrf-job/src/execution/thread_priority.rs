/// How the operating system ranks a thread against the others ready to run, the whole machine's included.
///
/// For the threads a frame waits on: raised above normal, they keep running while background work of any process, a
/// build or an updater, takes every core; a process's work at normal priority still runs wherever they leave a core.
/// Applied on Windows (`SetThreadPriority`); elsewhere the thread keeps the priority it started with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThreadPriority {
  Normal,
  AboveNormal,
}

impl ThreadPriority {
  /// Asks the operating system to run the calling thread at this priority; whether it took it.
  pub fn set_for_current_thread(self) -> bool {
    #[cfg(windows)]
    {
      self.set_windows()
    }

    #[cfg(not(windows))]
    {
      false
    }
  }

  #[cfg(windows)]
  #[expect(unsafe_code, reason = "sets the calling thread's priority through the Win32 API")]
  fn set_windows(self) -> bool {
    use windows::Win32::System::Threading::{
      GetCurrentThread, SetThreadPriority, THREAD_PRIORITY, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_NORMAL,
    };

    let priority: THREAD_PRIORITY = match self {
      Self::Normal => THREAD_PRIORITY_NORMAL,
      Self::AboveNormal => THREAD_PRIORITY_ABOVE_NORMAL,
    };

    // SAFETY: the pseudo handle of the calling thread is always valid.
    unsafe { SetThreadPriority(GetCurrentThread(), priority) }.is_ok()
  }
}
