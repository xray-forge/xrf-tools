#![expect(unsafe_code, reason = "ends the process through the C library's `_exit`")]

/// End of the calling process, as Unix systems do it.
pub(crate) struct PlatformExit;

impl PlatformExit {
  pub(crate) fn terminate(code: u8) -> ! {
    // SAFETY: `_exit` takes any code, reads no memory of the process and never returns.
    unsafe { libc::_exit(i32::from(code)) }
  }
}
