/// Id by which the operating system knows a thread of this process.
///
/// A minidump shows it on Windows only. On macOS another process, such as the dump's writer, has its own.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SystemThreadId(pub u32);

impl SystemThreadId {
  /// Returns the id of the calling thread: the thread id on Windows, and the Mach port's name on macOS. It is 0
  /// elsewhere.
  pub fn of_current() -> Self {
    #[cfg(windows)]
    {
      Self::read_windows()
    }

    #[cfg(target_os = "macos")]
    {
      Self::read_macos()
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
      Self(0)
    }
  }

  #[cfg(windows)]
  #[expect(unsafe_code, reason = "asks the Win32 API for the calling thread's id")]
  fn read_windows() -> Self {
    // SAFETY: the call takes nothing and cannot fail.
    Self(unsafe { windows::Win32::System::Threading::GetCurrentThreadId() })
  }

  #[cfg(target_os = "macos")]
  #[expect(unsafe_code, reason = "declares two functions of the system library")]
  fn read_macos() -> Self {
    use std::ffi::c_void;

    unsafe extern "C" {
      safe fn pthread_self() -> *mut c_void;
      fn pthread_mach_thread_np(thread: *mut c_void) -> u32;
    }

    // SAFETY: the calling thread is alive.
    Self(unsafe { pthread_mach_thread_np(pthread_self()) })
  }
}
