#![expect(unsafe_code, reason = "loads libraries through Win32")]

use std::ffi::CStr;
use std::io;
use std::path::{Path, PathBuf};

use windows::Win32::System::LibraryLoader::{
  LOAD_LIBRARY_FLAGS, LOAD_LIBRARY_SEARCH_SYSTEM32, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW,
};
use windows::core::HSTRING;

use crate::platform::windows_error::WindowsError;

/// Libraries as Windows loads them. The delay-load helper binds every later call to a loaded one by its name.
pub(crate) struct PlatformLibrary;

impl PlatformLibrary {
  /// Loads `file`, and the libraries it needs from its directory.
  ///
  /// # Safety
  ///
  /// The caller must trust `file` as its own code.
  pub(crate) unsafe fn load_linked(file: &Path, _symbol: &CStr) -> io::Result<()> {
    // Windows leaves this search undefined for a relative path.
    let file: PathBuf = std::path::absolute(file)?;

    // SAFETY: the caller trusts the library, as this function requires.
    unsafe { Self::load(&HSTRING::from(file.as_os_str()), LOAD_WITH_ALTERED_SEARCH_PATH) }
  }

  pub(crate) fn load_system(name: &str) -> io::Result<()> {
    // SAFETY: the flag limits the search to the system directory, whose libraries are the system's own.
    unsafe { Self::load(&HSTRING::from(name), LOAD_LIBRARY_SEARCH_SYSTEM32) }
  }

  /// Loads the library `name` for the life of the process.
  ///
  /// # Safety
  ///
  /// The library found by `flags` must be one the process trusts, because loading it runs its code.
  unsafe fn load(name: &HSTRING, flags: LOAD_LIBRARY_FLAGS) -> io::Result<()> {
    // SAFETY: the name is a terminated wide string that outlives the call, and the caller trusts the library.
    unsafe { LoadLibraryExW(name, None, flags) }
      .map(drop)
      .map_err(WindowsError::convert)
  }
}
