use std::fs::{File, OpenOptions};
use std::io;
use std::path::PathBuf;

/// Open log file and its path, held on Windows without delete sharing.
pub struct LogFile {
  pub path: PathBuf,
  pub file: File,
}

impl LogFile {
  /// `FILE_SHARE_READ | FILE_SHARE_WRITE`: other processes may read or append, but not delete or rename.
  #[cfg(windows)]
  const SHARE_READ_WRITE: u32 = 0x1 | 0x2;

  /// Creates the log at `path`, truncating any existing file.
  ///
  /// # Errors
  ///
  /// Returns the filesystem error when the file cannot be created.
  pub fn create(path: PathBuf) -> io::Result<Self> {
    let mut options: OpenOptions = OpenOptions::new();

    options.write(true).create(true).truncate(true);

    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, Self::SHARE_READ_WRITE);

    options.open(&path).map(|file| Self { path, file })
  }
}
