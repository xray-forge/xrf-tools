use std::env;
use std::path::{Path, PathBuf};

/// Folders of an installed application, laid out as an X-Ray game install: the executables at its root, native
/// libraries in `bin/`, written files in `appdata/`, licence notices in `licenses/`.
pub struct InstallLayout {
  root: PathBuf,
}

impl InstallLayout {
  /// Native libraries folder, flat, as X-Ray's own `bin\` holds its libraries.
  pub const BINARIES_DIRECTORY: &'static str = "bin";

  /// Licence and notice folder.
  pub const LICENSES_DIRECTORY: &'static str = "licenses";

  /// Creates the layout of the install rooted at `root`.
  pub fn new(root: PathBuf) -> Self {
    Self { root }
  }

  /// Creates the layout of the install holding the running executable, none where its folder cannot be told.
  pub fn locate_executable() -> Option<Self> {
    env::current_exe()
      .ok()
      .and_then(|executable| executable.parent().map(|directory| Self::new(directory.to_path_buf())))
  }

  /// Returns the install's root, which holds the executables.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Returns the native libraries folder.
  pub fn get_binaries_directory(&self) -> PathBuf {
    self.root.join(Self::BINARIES_DIRECTORY)
  }

  /// Returns native library `file` in the libraries folder where it is installed.
  pub fn locate_library(&self, file: &str) -> Option<PathBuf> {
    Some(self.get_binaries_directory().join(file)).filter(|library| library.is_file())
  }
}
