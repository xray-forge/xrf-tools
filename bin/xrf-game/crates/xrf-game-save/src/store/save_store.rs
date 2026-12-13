use std::fs::{self, File};
use std::io::{BufReader, ErrorKind};
use std::path::{Path, PathBuf};

use log::warn;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

use crate::file::save_file::SaveFile;
use crate::file::save_summary::SaveSummary;
use crate::store::save_listing::SaveListing;
use crate::store::save_name::SaveName;
use crate::store::save_read::SaveRead;

/// The directory saves are kept in, one file per save and beside each the save it replaced.
///
/// A write never leaves a save torn: the new file is written and synced under a hidden name, the old one is kept as
/// its backup by a hard link, and one rename puts the new one in place. At every instant the name holds the old save or
/// the new one, and once a second save is written the first stays as the backup. A save that does not read falls back
/// to its backup; a deleted save does not come back from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveStore {
  directory: PathBuf,
}

impl SaveStore {
  /// A save file's extension.
  pub const EXTENSION: &str = "xrfsave";
  /// Its backup's: the save's file name with this after it, so a listing of saves never takes a backup for one.
  pub const BACKUP_EXTENSION: &str = "xrfsave.bak";

  pub fn new(directory: PathBuf) -> Self {
    Self { directory }
  }

  pub fn get_directory(&self) -> &Path {
    &self.directory
  }

  /// The path of the save `name`.
  pub fn get_path(&self, name: &SaveName) -> PathBuf {
    self.directory.join(name.with_extension(Self::EXTENSION))
  }

  /// The path of the backup of the save `name`.
  pub fn get_backup_path(&self, name: &SaveName) -> PathBuf {
    self.directory.join(name.with_extension(Self::BACKUP_EXTENSION))
  }

  /// Writes a save's bytes as `name`, keeping the save it replaces as its backup, and returns its path.
  ///
  /// # Errors
  ///
  /// When the directory cannot be made, or the save cannot be written, synced or moved into place; the save that was
  /// there is then as it was.
  pub fn write(&self, name: &SaveName, bytes: &[u8]) -> XrfResult<PathBuf> {
    fs::create_dir_all(&self.directory)?;

    let path: PathBuf = self.get_path(name);
    let staged: StagedFile = StagedFile::stage(&path, &StagedFile::name_sibling(&path, "tmp")?, bytes)?;

    self.keep_backup(&path, &self.get_backup_path(name))?;
    staged.publish()?;

    Ok(path)
  }

  /// Reads the save `name`, or its backup where the save itself does not read.
  ///
  /// # Errors
  ///
  /// When there is no such save, or neither it nor its backup reads.
  pub fn read(&self, name: &SaveName) -> XrfResult<SaveRead> {
    let path: PathBuf = self.get_path(name);

    if !path.try_exists()? {
      return Err(XrfError::not_found(format!(
        "No save '{name}' at {}",
        format_path(&path)
      )));
    }

    let error: XrfError = match Self::read_file(&path) {
      Ok(file) => {
        return Ok(SaveRead {
          file,
          backup_reason: None,
        });
      }
      Err(error) => error,
    };
    let backup: PathBuf = self.get_backup_path(name);

    if !backup.try_exists()? {
      return Err(error);
    }

    match Self::read_file(&backup) {
      Ok(file) => {
        warn!("Save '{name}' does not read, so its backup, the save before it, is read instead: {error}");

        Ok(SaveRead {
          file,
          backup_reason: Some(error.to_string()),
        })
      }
      Err(backup_error) => Err(XrfError::invalid(format!(
        "Neither save '{name}' nor its backup reads: {error}; the backup: {backup_error}"
      ))),
    }
  }

  /// Reads the front of the save `name`: its header and thumbnail, without its body.
  ///
  /// # Errors
  ///
  /// When the file does not open or its front does not read.
  pub fn read_summary(&self, name: &SaveName) -> XrfResult<SaveSummary> {
    SaveSummary::read(&mut BufReader::new(File::open(self.get_path(name))?))
  }

  /// Lists every save in the directory, newest first and those whose front does not read last; an absent directory
  /// holds none.
  ///
  /// # Errors
  ///
  /// When the directory exists but does not list.
  pub fn list(&self) -> XrfResult<Vec<SaveListing>> {
    let entries: fs::ReadDir = match fs::read_dir(&self.directory) {
      Ok(entries) => entries,
      Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
      Err(error) => return Err(error.into()),
    };
    let mut listings: Vec<SaveListing> = Vec::new();

    for entry in entries {
      let path: PathBuf = entry?.path();

      if path.extension().and_then(|extension| extension.to_str()) != Some(Self::EXTENSION) {
        continue;
      }

      // A file named as no save can be is someone else's, never listed.
      let Some(name) = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| SaveName::new(stem).ok())
      else {
        continue;
      };

      listings.push(SaveListing {
        summary: self.read_summary(&name),
        name,
      });
    }

    listings.sort_by(|left, right| {
      right
        .get_written_unix_ms()
        .cmp(&left.get_written_unix_ms())
        .then_with(|| left.name.cmp(&right.name))
    });

    Ok(listings)
  }

  /// Finds the save written last that reads, which a load without a name reads, as X-Ray's `load_last_save`.
  ///
  /// # Errors
  ///
  /// When the directory exists but does not list.
  pub fn find_last(&self) -> XrfResult<Option<SaveName>> {
    Ok(
      self
        .list()?
        .into_iter()
        .find(|listing| listing.summary.is_ok())
        .map(|listing| listing.name),
    )
  }

  /// Lists the saves among `names` that exist, in `names`' order, as [`Self::list`] would show them.
  ///
  /// # Errors
  ///
  /// When whether a save exists cannot be told.
  pub fn read_listings(&self, names: &[SaveName]) -> XrfResult<Vec<SaveListing>> {
    let mut listings: Vec<SaveListing> = Vec::with_capacity(names.len());

    for name in names {
      if self.get_path(name).try_exists()? {
        listings.push(SaveListing {
          summary: self.read_summary(name),
          name: name.clone(),
        });
      }
    }

    Ok(listings)
  }

  /// Deletes the save `name` and its backup.
  ///
  /// # Errors
  ///
  /// When there is no such save, or either file does not delete.
  pub fn delete(&self, name: &SaveName) -> XrfResult<()> {
    fs::remove_file(self.get_path(name))?;

    match fs::remove_file(self.get_backup_path(name)) {
      Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
      _ => Ok(()),
    }
  }

  /// Keeps the save at `path` as `backup`, replacing the backup before it; a first save keeps nothing.
  fn keep_backup(&self, path: &Path, backup: &Path) -> XrfResult<()> {
    if let Err(error) = fs::remove_file(backup)
      && error.kind() != ErrorKind::NotFound
    {
      return Err(error.into());
    }

    match fs::hard_link(path, backup) {
      Ok(()) => Ok(()),
      Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
      // A file system without hard links still keeps a backup, as a synced copy.
      Err(error) => {
        warn!(
          "Save directory {} takes no hard link, so a backup is copied: {error}",
          format_path(&self.directory)
        );

        Ok(StagedFile::write(backup, &fs::read(path)?)?)
      }
    }
  }

  fn read_file(path: &Path) -> XrfResult<SaveFile> {
    SaveFile::decode(&fs::read(path)?)
  }
}
