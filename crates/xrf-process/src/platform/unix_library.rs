#![expect(unsafe_code, reason = "looks symbols up through the platform loader's C API")]

use std::ffi::{CStr, c_void};
use std::io;
use std::path::Path;

/// Libraries as the Unix loader handles them: a linked one is loaded when the process starts.
pub(crate) struct PlatformLibrary;

impl PlatformLibrary {
  /// Checks that `symbol` is loaded; it loads nothing, so any `file` is sound.
  pub(crate) unsafe fn load_linked(_file: &Path, symbol: &CStr) -> io::Result<()> {
    // SAFETY: looks a terminated name up among the loaded images; nothing is called through it.
    let address: *mut c_void = unsafe { libc::dlsym(libc::RTLD_DEFAULT, symbol.as_ptr()) };

    if address.is_null() {
      return Err(io::Error::new(
        io::ErrorKind::NotFound,
        "it was not loaded with the application",
      ));
    }

    Ok(())
  }

  /// Returns an error, because only Windows binaries load the system's libraries late.
  pub(crate) fn load_system(_name: &str) -> io::Result<()> {
    Err(io::Error::new(
      io::ErrorKind::Unsupported,
      "a system library is loaded by name only on Windows",
    ))
  }
}
