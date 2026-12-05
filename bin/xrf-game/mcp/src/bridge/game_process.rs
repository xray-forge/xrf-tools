use std::path::Path;

/// Game process from its attach file: id and expected executable name, so a reused id is not mistaken for the game.
pub(crate) struct GameProcess {
  /// Process id.
  id: u32,
  /// Expected executable file name.
  image: String,
}

impl GameProcess {
  /// Longest executable path Windows returns, in UTF-16 units.
  #[cfg(windows)]
  const LONGEST_PATH: usize = 32_768;

  /// Longest executable path macOS returns, in bytes.
  #[cfg(target_os = "macos")]
  const LONGEST_PATH: usize = libc::PROC_PIDPATHINFO_MAXSIZE as usize;

  /// Creates process `id` expected to run `image`, such as `xrf-game.exe`.
  pub(crate) fn new(id: u32, image: &str) -> Self {
    Self {
      id,
      image: image.to_owned(),
    }
  }

  /// Returns whether the process still runs that executable, asking the system; `None` when it will not say, as for
  /// another user's process.
  #[cfg(windows)]
  #[expect(unsafe_code, reason = "asks Windows about another process through a handle to it")]
  pub(crate) fn is_running(&self) -> Option<bool> {
    use windows::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, HANDLE, WAIT_TIMEOUT};
    use windows::Win32::System::Threading::{
      OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
      QueryFullProcessImageNameW, WaitForSingleObject,
    };
    use windows::core::{Error, PWSTR};

    // SAFETY: plain Win32 call; a failure is returned as an error rather than an invalid handle.
    let opened: Result<HANDLE, Error> =
      unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, self.id) };
    let handle: HANDLE = match opened {
      Ok(handle) => handle,
      // Windows names no process by that id any more.
      Err(error) if error.code() == ERROR_INVALID_PARAMETER.to_hresult() => return Some(false),
      Err(_) => return None,
    };
    // A handle outlives its process, so an exited one is told apart by its handle being signalled.
    // SAFETY: `handle` was opened above with the right to wait on it; a zero timeout only asks whether it ended.
    let is_live: bool = unsafe { WaitForSingleObject(handle, 0) } == WAIT_TIMEOUT;
    // An exited process has no image left to name.
    let answer: Option<bool> = if is_live {
      let mut path: Vec<u16> = vec![0; Self::LONGEST_PATH];
      let mut length: u32 = u32::try_from(path.len()).unwrap_or(u32::MAX);
      // SAFETY: `path` holds `length` UTF-16 units for the call to fill, and the call writes back how many it did.
      let read: Result<(), Error> =
        unsafe { QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &raw mut length) };

      read.ok().map(|()| {
        path.truncate(usize::try_from(length).unwrap_or(0));

        self.is_image(Path::new(&String::from_utf16_lossy(&path)))
      })
    } else {
      Some(false)
    };

    // SAFETY: `handle` was opened above and is closed exactly once, whatever was read through it.
    if let Err(error) = unsafe { CloseHandle(handle) } {
      log::warn!("Failed to close the handle of process {}: {error}", self.id);
    }

    answer
  }

  /// Returns whether the process still runs that executable, from its kernel link; `None` when unreadable, as for
  /// another user's process. A replaced executable links as `<path> (deleted)` and still counts.
  #[cfg(target_os = "linux")]
  pub(crate) fn is_running(&self) -> Option<bool> {
    match std::fs::read_link(format!("/proc/{}/exe", self.id)) {
      Ok(executable) => {
        let link: String = executable.to_string_lossy().into_owned();

        Some(self.is_image(Path::new(link.strip_suffix(" (deleted)").unwrap_or(&link))))
      }
      Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(false),
      Err(_) => None,
    }
  }

  /// Returns whether the process still runs that executable, from the path the kernel keeps for it; `None` when it
  /// will not say, as for another user's process.
  #[cfg(target_os = "macos")]
  #[expect(unsafe_code, reason = "asks macOS for another process's executable path")]
  pub(crate) fn is_running(&self) -> Option<bool> {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    // No process has an id past the kernel's signed one.
    let Ok(id) = libc::c_int::try_from(self.id) else {
      return Some(false);
    };
    let mut path: Vec<u8> = vec![0; Self::LONGEST_PATH];
    // SAFETY: `path` holds the byte count passed, which the call writes no further than, answering how many it wrote.
    let length: libc::c_int = unsafe {
      libc::proc_pidpath(
        id,
        path.as_mut_ptr().cast(),
        u32::try_from(path.len()).unwrap_or(u32::MAX),
      )
    };

    if length > 0 {
      path.truncate(usize::try_from(length).unwrap_or(0));

      return Some(self.is_image(Path::new(OsStr::from_bytes(&path))));
    }

    match std::io::Error::last_os_error().raw_os_error() {
      // macOS names no process by that id any more.
      Some(libc::ESRCH) => Some(false),
      _ => None,
    }
  }

  /// Returns whether `executable`'s file name is the game's, ignoring case on Windows.
  fn is_image(&self, executable: &Path) -> bool {
    executable.file_name().is_some_and(|name| {
      let name: std::borrow::Cow<'_, str> = name.to_string_lossy();

      if cfg!(windows) {
        name.eq_ignore_ascii_case(&self.image)
      } else {
        name == self.image.as_str()
      }
    })
  }
}
