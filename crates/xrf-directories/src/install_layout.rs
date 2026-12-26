use std::env;
use std::path::{Path, PathBuf};

/// Directories of an installed application, laid out as an X-Ray game install: the executables at its root, native
/// libraries in `bin/`, written files in `appdata/`, licence notices in `licenses/`.
pub struct InstallLayout {
  root: PathBuf,
}

impl InstallLayout {
  /// Directory of native libraries, flat like X-Ray's own `bin\`.
  pub const BINARIES_DIRECTORY: &'static str = "bin";

  /// Creates the layout of the install rooted at `root`.
  pub fn new(root: PathBuf) -> Self {
    Self { root }
  }

  /// Creates the layout of the install holding the running executable; `None` when its directory is unknown.
  pub fn locate_executable() -> Option<Self> {
    env::current_exe()
      .ok()
      .and_then(|executable| executable.parent().map(|directory| Self::new(directory.to_path_buf())))
  }

  /// Returns the install's root directory, which holds the executables.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Returns the native libraries directory.
  pub fn get_binaries_directory(&self) -> PathBuf {
    self.root.join(Self::BINARIES_DIRECTORY)
  }

  /// Returns the path of the native library `file`, or `None` when it is not installed.
  pub fn locate_library(&self, file: &str) -> Option<PathBuf> {
    Some(self.get_binaries_directory().join(file)).filter(|library| library.is_file())
  }
}
