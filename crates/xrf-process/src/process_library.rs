#![expect(
  unsafe_code,
  reason = "loading a library runs its code, which the caller answers for"
)]

use std::ffi::CStr;
use std::io;
use std::path::Path;

use crate::platform::PlatformLibrary;

/// Native libraries of the calling process. A loaded one stays for the life of the process.
pub struct ProcessLibrary;

impl ProcessLibrary {
  /// Makes a library this binary links against callable.
  ///
  /// Windows binaries delay-load the library, so `file` is loaded and later calls bind to it by its name. Elsewhere the
  /// system loaded it at start, or left it out when linked weakly, so the call only looks for `symbol`, one of its
  /// functions.
  ///
  /// # Errors
  ///
  /// Returns the system's reason when `file` does not load, or `ErrorKind::NotFound` when `symbol` is not loaded.
  ///
  /// # Safety
  ///
  /// `file` must be a library the application ships or trusts as its own code, because loading it runs its
  /// initializers.
  pub unsafe fn load_linked(file: &Path, symbol: &CStr) -> io::Result<()> {
    // SAFETY: the caller trusts the library, as this function requires.
    unsafe { PlatformLibrary::load_linked(file, symbol) }
  }

  /// Loads the library `name` of the operating system, so later calls bind to it.
  ///
  /// Only the system directory is searched, never the application's or the working directory.
  ///
  /// # Errors
  ///
  /// Returns the system's reason when the library does not load, `ErrorKind::InvalidInput` when `name` is not a bare
  /// file name, and `ErrorKind::Unsupported` on systems other than Windows.
  pub fn load_system(name: &str) -> io::Result<()> {
    // A path would be loaded from where it points, not from the system directory.
    if name.contains(['/', '\\', ':']) {
      return Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{name} is a path, not a library's name"),
      ));
    }

    PlatformLibrary::load_system(name)
  }
}
