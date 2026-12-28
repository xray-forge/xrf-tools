#![expect(unsafe_code, reason = "ends the process through Win32")]

use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};

/// End of the calling process, as Windows does it.
pub(crate) struct PlatformExit;

impl PlatformExit {
  pub(crate) fn terminate(code: u8) -> ! {
    // SAFETY: the pseudo handle of the current process is always valid and needs no closing.
    let _ = unsafe { TerminateProcess(GetCurrentProcess(), u32::from(code)) };

    std::process::abort()
  }
}
