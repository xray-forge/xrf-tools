use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};

use crate::host_path::{format_path, format_portable_path};
use crate::staging::StagedFile;

/// Files a packed file unpacks into, held in memory by name. Names are kept in lower case, so a directory reads the
/// same on every host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnpackedDirectory {
  /// Path that errors name the files by; it need not exist.
  path: PathBuf,
  files: BTreeMap<String, Vec<u8>>,
}

impl UnpackedDirectory {
  /// Creates an empty directory whose errors name files under `path`.
  pub fn new(path: impl Into<PathBuf>) -> Self {
    Self {
      path: path.into(),
      files: BTreeMap::new(),
    }
  }

  /// Reads the files directly inside the directory at `path` whose lowercase names `is_wanted` accepts, and no others.
  ///
  /// # Errors
  ///
  /// Returns an IO error when `path` is not a directory or a wanted file cannot be read, and an invalid error when two
  /// wanted names differ only in case.
  pub fn read_from_path(path: &Path, is_wanted: impl Fn(&str) -> bool) -> XrfResult<Self> {
    let unread = |path: &Path, error: std::io::Error| {
      XrfError::io(format!("{} was not read: {error}", format_path(path)), error.kind())
    };

    if !path.is_dir() {
      return Err(XrfError::io(
        format!("{} is not a directory", format_path(path)),
        ErrorKind::NotFound,
      ));
    }

    let mut directory: Self = Self::new(path);

    for entry in fs::read_dir(path).map_err(|error| unread(path, error))? {
      let file: PathBuf = entry.map_err(|error| unread(path, error))?.path();

      if let Some(name) = file.file_name().and_then(|name| name.to_str())
        && is_wanted(&name.to_lowercase())
        && file.is_file()
      {
        if directory.contains(&name.to_lowercase()) {
          return Err(XrfError::invalid(format!(
            "{} holds two files named {name}, differing only in case",
            format_path(path)
          )));
        }

        directory.insert(name, fs::read(&file).map_err(|error| unread(&file, error))?);
      }
    }

    Ok(directory)
  }

  /// Writes every file into the directory at `path`, creating it. Each file is staged, so a failure keeps the previous
  /// one.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be created or a file cannot be written.
  pub fn write_to_path(&self, path: &Path) -> XrfResult {
    fs::create_dir_all(path)?;

    for (name, bytes) in &self.files {
      StagedFile::write(&path.join(name), bytes)?;
    }

    Ok(())
  }

  /// Inserts the file `name`, replacing one already there.
  pub fn insert(&mut self, name: &str, bytes: Vec<u8>) {
    self.files.insert(name.to_lowercase(), bytes);
  }

  pub fn contains(&self, name: &str) -> bool {
    self.files.contains_key(name)
  }

  /// Returns the bytes of the file `name`, given in lower case.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming the file when the directory does not hold it.
  pub fn read(&self, name: &str) -> XrfResult<&[u8]> {
    self.files.get(name).map(Vec::as_slice).ok_or_else(|| {
      XrfError::io(
        format!("{} is not there", format_path(&self.get_file_path(name))),
        ErrorKind::NotFound,
      )
    })
  }

  pub fn get_path(&self) -> &Path {
    &self.path
  }

  /// Returns the path errors name the file `name` by, separated by `/` on every host.
  pub fn get_file_path(&self, name: &str) -> PathBuf {
    PathBuf::from(format_portable_path(self.path.join(name)))
  }

  /// Returns the files, ordered by name.
  pub fn into_files(self) -> BTreeMap<String, Vec<u8>> {
    self.files
  }
}
