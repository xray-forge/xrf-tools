use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};

use crate::host_path::{format_path, format_portable_path};
use crate::staging::StagedFile;

/// The files one packed file unpacks into, held in memory: a format reads and writes them here, and whoever asked puts
/// them on disk, into a tree or nowhere. Names are kept in lower case, so a directory reads the same on every host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnpackedDirectory {
  /// Where the directory stands or is to stand, which errors name its files by.
  path: PathBuf,
  files: BTreeMap<String, Vec<u8>>,
}

impl UnpackedDirectory {
  /// An empty directory, its files to be named under `path`.
  pub fn new(path: impl Into<PathBuf>) -> Self {
    Self {
      path: path.into(),
      files: BTreeMap::new(),
    }
  }

  /// The files standing directly in the directory at `path` whose lowercase names `is_wanted` takes. The rest are not
  /// read, as a directory named by mistake can hold anything.
  ///
  /// # Errors
  ///
  /// Returns an IO error when `path` is not a directory, or a file in it cannot be read, and an invalid
  /// error when the names of two wanted files differ only in case, as either could be the one meant.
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

  /// Writes every file into the directory at `path`, creating it: each staged beside its place, so a failure leaves the
  /// file that was there.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be created, or a file cannot be written.
  pub fn write_to_path(&self, path: &Path) -> XrfResult {
    fs::create_dir_all(path)?;

    for (name, bytes) in &self.files {
      StagedFile::write(&path.join(name), bytes)?;
    }

    Ok(())
  }

  /// Puts `bytes` in as the file `name`, in place of one already there.
  pub fn insert(&mut self, name: &str, bytes: Vec<u8>) {
    self.files.insert(name.to_lowercase(), bytes);
  }

  pub fn contains(&self, name: &str) -> bool {
    self.files.contains_key(name)
  }

  /// The bytes of the file `name`, given in lower case.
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

  /// What errors name the file `name` by: separated by `/`, which every host also opens, so a report naming it reads
  /// the same wherever it was written.
  pub fn get_file_path(&self, name: &str) -> PathBuf {
    PathBuf::from(format_portable_path(self.path.join(name)))
  }

  /// The files by name, in the order of their names.
  pub fn into_files(self) -> BTreeMap<String, Vec<u8>> {
    self.files
  }
}
