use std::path::Path;

use xrf_process::Process;

/// Process named by an attach file, checked by id and executable name so a reused id is not mistaken for the game.
pub(crate) struct GameProcess {
  /// Process id.
  id: u32,
  /// Expected executable file name.
  image: String,
}

impl GameProcess {
  /// Creates process `id` expected to run `image`, such as `xrf-game.exe`.
  pub(crate) fn new(id: u32, image: &str) -> Self {
    Self {
      id,
      image: image.to_owned(),
    }
  }

  /// Returns whether the process still runs that executable; `None` when the system will not say, as for another user's
  /// process.
  pub(crate) fn is_running(&self) -> Option<bool> {
    Process::new(self.id)
      .find_executable()
      .ok()
      .map(|executable| executable.is_some_and(|executable| self.is_image(&executable)))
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
