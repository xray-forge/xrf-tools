use std::io::{BufReader, ErrorKind};
use std::path::{Path, PathBuf};

use log::warn;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, StagedFile, format_path};

use crate::file::save_file::SaveFile;
use crate::file::save_summary::SaveSummary;
use crate::store::save_listing::SaveListing;
use crate::store::save_name::SaveName;
use crate::store::save_read::SaveRead;
use crate::store::save_slot::SaveSlot;

/// Directory of saves, one file for each [`SaveSlot`] with a backup of the save it replaced beside it.
///
/// A write never leaves a damaged save. The new file is written and synced under a hidden name, the old one is
/// hard-linked as its backup, and one rename puts the new one in place. A save that does not read falls back to its
/// backup, but a deleted save does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveStore {
  // todo: Put the store behind a storage interface, with these files, a platform's cloud (Steam Cloud) and a console's
  //  save containers as implementations, each keeping a slot whole, as Unreal's `ISaveGameSystem` and the Xbox GDK's
  //  game saves do. Slots, names and the file's layout stay as they are.
  directory: PathBuf,
}

impl SaveStore {
  /// Extension of a save file.
  pub const EXTENSION: &str = "xrfgs";
  /// Extension of a backup. A listing of saves skips it.
  pub const BACKUP_EXTENSION: &str = "xrfgs.bak";

  pub fn new(directory: PathBuf) -> Self {
    Self { directory }
  }

  pub fn get_directory(&self) -> &Path {
    &self.directory
  }

  /// Returns the path of the save in `slot`.
  pub fn get_path(&self, slot: &SaveSlot) -> PathBuf {
    self.directory.join(slot.with_extension(Self::EXTENSION))
  }

  /// Returns the path of the backup of the save in `slot`.
  pub fn get_backup_path(&self, slot: &SaveSlot) -> PathBuf {
    self.directory.join(slot.with_extension(Self::BACKUP_EXTENSION))
  }

  /// Writes a save's bytes in `slot`, keeps the save it replaces as the backup, and returns the path.
  ///
  /// # Errors
  ///
  /// Returns an error, leaving the current save unchanged, when the directory cannot be created or the save cannot be
  /// written, synced or renamed.
  pub fn write(&self, slot: &SaveSlot, bytes: &[u8]) -> XrfResult<PathBuf> {
    xrf_fs::create_dir_all(&self.directory)?;

    let path: PathBuf = self.get_path(slot);
    let staged: StagedFile = StagedFile::stage(&path, &StagedFile::name_sibling(&path, "tmp")?, bytes)?;

    self.keep_backup(&path, &self.get_backup_path(slot))?;
    staged.publish()?;

    Ok(path)
  }

  /// Reads the save in `slot`, or its backup when the save does not read.
  ///
  /// # Errors
  ///
  /// Returns an error when the save does not exist, or neither it nor its backup reads.
  pub fn read(&self, slot: &SaveSlot) -> XrfResult<SaveRead> {
    let path: PathBuf = self.get_path(slot);

    if !path.try_exists()? {
      return Err(XrfError::not_found(format!(
        "No save in slot '{slot}' at {}",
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
    let backup: PathBuf = self.get_backup_path(slot);

    if !backup.try_exists()? {
      return Err(error);
    }

    match Self::read_file(&backup) {
      Ok(file) => {
        warn!("Save slot '{slot}' does not read, so its backup, the save before it, is read instead: {error}");

        Ok(SaveRead {
          file,
          backup_reason: Some(error.to_string()),
        })
      }
      Err(backup_error) => Err(XrfError::invalid(format!(
        "Neither the save in slot '{slot}' nor its backup reads: {error}; the backup: {backup_error}"
      ))),
    }
  }

  /// Reads the header and thumbnail of the save in `slot`, without its body.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not open or its front does not read.
  pub fn read_summary(&self, slot: &SaveSlot) -> XrfResult<SaveSummary> {
    SaveSummary::read(&mut BufReader::new(File::open(self.get_path(slot))?))
  }

  /// Lists every save, newest first and those whose front does not read last. A missing directory has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory exists but cannot be listed.
  pub fn list(&self) -> XrfResult<Vec<SaveListing>> {
    let entries: xrf_fs::ReadDir = match xrf_fs::read_dir(&self.directory) {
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

      // A file whose name cannot be a slot is not the store's.
      let Some(slot) = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| SaveSlot::new(stem).ok())
      else {
        continue;
      };

      listings.push(SaveListing {
        summary: self.read_summary(&slot),
        slot,
      });
    }

    listings.sort_by(|left, right| {
      right
        .get_written_unix_ms()
        .cmp(&left.get_written_unix_ms())
        .then_with(|| left.slot.cmp(&right.slot))
    });

    Ok(listings)
  }

  /// Finds the newest save that reads, as X-Ray's `load_last_save` does.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory exists but cannot be listed.
  pub fn find_last(&self) -> XrfResult<Option<SaveListing>> {
    Ok(self.list()?.into_iter().find(|listing| listing.summary.is_ok()))
  }

  /// Finds the save displayed as `name`, ignoring case, the newest of several, or else the save in the slot called
  /// `name`.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory exists but cannot be listed.
  pub fn find(&self, name: &SaveName) -> XrfResult<Option<SaveListing>> {
    let mut listings: Vec<SaveListing> = self.list()?;
    let found: Option<usize> = listings.iter().position(|listing| listing.is_named(name)).or_else(|| {
      listings
        .iter()
        .position(|listing| listing.slot.as_str() == name.as_str())
    });

    Ok(found.map(|index| listings.swap_remove(index)))
  }

  /// Returns the slot for a save named `name`: that of the save it replaces, or else a new one made from the name.
  ///
  /// A new slot is numbered when its name is taken by a save, a backup or the quick-saves.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory exists but cannot be listed, or a slot cannot be checked.
  pub fn find_slot(&self, name: &SaveName) -> XrfResult<SaveSlot> {
    if let Some(listing) = self.list()?.into_iter().find(|listing| listing.is_named(name)) {
      return Ok(listing.slot);
    }

    let first: SaveSlot = SaveSlot::from_name(name);
    let mut slot: SaveSlot = first.clone();
    let mut number: usize = 1;

    while slot.is_quick() || self.get_path(&slot).try_exists()? || self.get_backup_path(&slot).try_exists()? {
      number += 1;
      slot = first.with_number(number);
    }

    Ok(slot)
  }

  /// Lists the existing saves in `slots`, in the order given.
  ///
  /// # Errors
  ///
  /// Returns an error when a slot cannot be checked.
  pub fn read_listings(&self, slots: &[SaveSlot]) -> XrfResult<Vec<SaveListing>> {
    let mut listings: Vec<SaveListing> = Vec::with_capacity(slots.len());

    for slot in slots {
      if self.get_path(slot).try_exists()? {
        listings.push(SaveListing {
          summary: self.read_summary(slot),
          slot: slot.clone(),
        });
      }
    }

    Ok(listings)
  }

  /// Deletes the save in `slot` and its backup.
  ///
  /// # Errors
  ///
  /// Returns an error when the save does not exist, or either file cannot be deleted.
  pub fn delete(&self, slot: &SaveSlot) -> XrfResult<()> {
    xrf_fs::remove_file(self.get_path(slot))?;

    match xrf_fs::remove_file(self.get_backup_path(slot)) {
      Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
      _ => Ok(()),
    }
  }

  /// Keeps the save at `path` as `backup`, replacing the earlier backup. Does nothing when there is no save yet.
  fn keep_backup(&self, path: &Path, backup: &Path) -> XrfResult<()> {
    if let Err(error) = xrf_fs::remove_file(backup)
      && error.kind() != ErrorKind::NotFound
    {
      return Err(error.into());
    }

    match xrf_fs::hard_link(path, backup) {
      Ok(()) => Ok(()),
      Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
      // On a file system without hard links the backup is a synced copy.
      Err(error) => {
        warn!(
          "Save directory {} takes no hard link, so a backup is copied: {error}",
          format_path(&self.directory)
        );

        Ok(StagedFile::write(backup, &xrf_fs::read(path)?)?)
      }
    }
  }

  fn read_file(path: &Path) -> XrfResult<SaveFile> {
    SaveFile::decode(&xrf_fs::read(path)?)
  }
}
