/// Priority of a thread against every ready thread of the machine.
///
/// Raise only threads a frame waits on: they keep running while background work of any process takes every core. It
/// works on Windows (`SetThreadPriority`); elsewhere the priority stays unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThreadPriority {
  Normal,
  AboveNormal,
}

impl ThreadPriority {
  /// Sets the priority of the calling thread, and returns whether the operating system accepted it.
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
