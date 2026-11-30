#[cfg(any(windows, target_os = "linux"))]
use std::path::Path;

/// A game's process as its attach file records it: its id, and the name of the executable it should be running, so an
/// id the system gave to another program since is not taken for the game.
pub(crate) struct GameProcess {
  /// The process id.
  id: u32,
  /// The executable's file name it should be running.
  image: String,
}

impl GameProcess {
  /// The longest path Windows answers for a process's executable, in UTF-16 units.
  #[cfg(windows)]
  const LONGEST_PATH: usize = 32_768;

  /// The process `id`, running the executable named `image` (its file name, as `xrf-game.exe`).
  pub(crate) fn new(id: u32, image: &str) -> Self {
    Self {
      id,
      image: image.to_owned(),
    }
  }

  /// Whether the process still runs that executable, asked of the system directly; none where the system will not say,
  /// as for a process another user owns.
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

  /// Whether the process still runs that executable, read from the link the kernel keeps to it; none where the link
  /// cannot be read, as for a process another user owns. A game whose executable a build replaced since it started
  /// links to it as `<path> (deleted)`, and is still the game.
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

  /// Never known on these systems.
  #[cfg(not(any(windows, target_os = "linux")))]
  pub(crate) fn is_running(&self) -> Option<bool> {
    // todo: ask macOS and the BSDs whether process `self.id` runs `self.image` (`proc_pidpath` on macOS), so a stale
    //  attach file is said as such there too.
    let _ = (self.id, &self.image);

    None
  }

  /// Whether `executable` is the game's by its file name, which Windows compares regardless of case.
  #[cfg(any(windows, target_os = "linux"))]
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
