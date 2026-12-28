use std::io;

use windows::Win32::Foundation::WIN32_ERROR;
use windows::core::Error;

/// Errors of Win32 calls as the standard library describes them.
pub(crate) struct WindowsError;

impl WindowsError {
  /// Converts `error`, unwrapping a Win32 code from its `HRESULT` so the kind and code are the system's own.
  pub(crate) fn convert(error: Error) -> io::Error {
    WIN32_ERROR::from_error(&error).map_or_else(
      || io::Error::from(error),
      |code| io::Error::from_raw_os_error(code.0.cast_signed()),
    )
  }
}
