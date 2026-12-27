use std::fmt::Debug;
use std::io::Result as IoResult;
use std::path::{Path, PathBuf};

use xrf_archive::ArchiveDescriptor;
use xrf_error::{XrfError, XrfResult};

use crate::asset::XrayAssetContainer;
use crate::path::XrayPathCollision;
use crate::search::XrayShadowedCopy;
use crate::source::{XrayFileStamp, XrayOutsideEntries, XraySourceKind};

/// Returns a source label from the name of its directory or volume set, for [`XrayAssetSource::get_label`].
pub fn label_from_path(path: &Path) -> String {
  path
    .file_name()
    .map_or_else(|| path.display().to_string(), |name| name.to_string_lossy().to_string())
}

/// Asset source addressed by normalized paths relative to itself.
pub trait XrayAssetSource: Debug + Send + Sync {
  /// Returns a short name for reports, such as a directory or volume-set name.
  fn get_label(&self) -> &str;

  /// Returns the kind of the source's physical storage.
  fn get_kind(&self) -> XraySourceKind;

  /// Returns whether a commit may write, create and delete files in this source, each at [`Self::get_writable_path`].
  fn is_writable(&self) -> bool;

  /// Returns the directory root or the directory containing the archive volumes.
  fn get_root_path(&self) -> &Path;

  /// Returns whether the source holds a source-relative logical path.
  fn contains(&self, path: &str) -> bool {
    self.locate(path).is_some()
  }

  /// Locates an entry in its physical container.
  fn locate(&self, path: &str) -> Option<XrayAssetContainer>;

  /// Reads an existing entry.
  fn read(&self, path: &str) -> XrfResult<Vec<u8>>;

  /// Reads an entry as [`Self::read`] does, decoding it on every worker of the current Rayon pool when it is stored in
  /// independent blocks. The default reads on the calling thread.
  ///
  /// The caller must hold no lock that another job of the pool may wait for, including a `OnceLock` being filled. This
  /// thread runs other jobs while it waits, and one waiting for that lock would never return.
  fn read_parallel(&self, path: &str) -> XrfResult<Vec<u8>> {
    self.read(path)
  }

  /// Reads an entry and checks it against its recorded checksum. The default does not check, since a loose file has no
  /// recorded checksum.
  fn read_verified(&self, path: &str) -> XrfResult<Vec<u8>> {
    self.read(path)
  }

  /// Reads the first `count` bytes of an entry, or all of a shorter one. The default reads the whole entry.
  fn read_head(&self, path: &str, count: usize) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = self.read(path)?;

    bytes.truncate(count);

    Ok(bytes)
  }

  /// Returns the host path of a source-relative path: the file holding it, or the place for a new one. `None` for a
  /// read-only source.
  fn get_writable_path(&self, path: &str) -> Option<PathBuf> {
    let _ = path;

    None
  }

  /// Finds the ignored prefix a source-relative path lies under, where a written file would never be found. `None` when
  /// the source takes the path.
  fn find_ignored_prefix(&self, path: &str) -> Option<&str> {
    let _ = path;

    None
  }

  /// Returns this source with the `created` paths added and the `deleted` ones removed on disk, without reading it
  /// again.
  ///
  /// # Errors
  ///
  /// Returns an error when a path is not a valid X-Ray logical path, or the source cannot be changed, as an archive
  /// cannot.
  fn with_changes(&self, created: &[&str], deleted: &[&str]) -> XrfResult<Box<dyn XrayAssetSource>> {
    let _ = (created, deleted);

    Err(XrfError::unsupported(format!(
      "source '{}' cannot take changes in place",
      self.get_label()
    )))
  }

  /// Reads the source's directory again and returns a source of what it holds now. `None` when entries cannot change in
  /// place, or when part of the directory cannot be read, so a missing file is not taken for a deleted one.
  ///
  /// Interrupted commits below the directory are settled first, so call it only when no commit of this process can be
  /// running.
  ///
  /// # Errors
  ///
  /// Returns an error when a path is not a valid X-Ray logical path.
  fn read_again(&self) -> XrfResult<Option<Box<dyn XrayAssetSource>>> {
    Ok(None)
  }

  /// Reads the directory as [`Self::read_again`] does, but in parallel on the caller's pool and settling nothing. `None`
  /// also when a commit is running or was interrupted below it.
  ///
  /// Call it under no lock that a job of the pool may want.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_again`] does.
  fn read_again_parallel(&self) -> XrfResult<Option<Box<dyn XrayAssetSource>>> {
    Ok(None)
  }

  /// Lists source-relative logical paths, already normalized, optionally only those under a component prefix.
  fn list_entries<'a>(&'a self, prefix: Option<&'a str>) -> Box<dyn Iterator<Item = String> + 'a>;

  /// Lists source-relative logical paths with their containers, as [`Self::list_entries`] and [`Self::locate`] do.
  /// Entries that cannot be located are left out.
  fn list_located_entries<'a>(
    &'a self,
    prefix: Option<&'a str>,
  ) -> Box<dyn Iterator<Item = (String, XrayAssetContainer)> + 'a> {
    Box::new(self.list_entries(prefix).filter_map(|path| {
      let container: XrayAssetContainer = self.locate(&path)?;

      Some((path, container))
    }))
  }

  /// Returns the number of engine identities in this source, whether or not another mount hides them.
  fn count_entries(&self) -> usize {
    self.list_entries(None).count()
  }

  /// Returns the volumes of this source in merge order, where a later one wins.
  fn list_volumes(&self) -> &[ArchiveDescriptor] {
    &[]
  }

  /// Returns the size in bytes of an entry without reading it.
  fn get_size(&self, path: &str) -> Option<u64>;

  /// Returns the current stamp of an entry's file, or `None` when the file is gone or entries cannot change in place.
  ///
  /// # Errors
  ///
  /// Returns an error when the file exists and cannot be inspected.
  fn get_stamp(&self, path: &str) -> IoResult<Option<XrayFileStamp>> {
    let _ = path;

    Ok(None)
  }

  /// Returns the recorded CRC32 of an entry's unpacked payload, or `None` when it would have to be read.
  fn get_recorded_crc(&self, path: &str) -> Option<u32> {
    let _ = path;

    None
  }

  /// Returns the files no lookup reaches, because another file of this source has their engine identity.
  fn get_collisions(&self) -> &[XrayPathCollision] {
    &[]
  }

  /// Returns the copies this source holds behind its own winners.
  fn list_shadowed(&self) -> &[XrayShadowedCopy] {
    &[]
  }

  /// Returns per volume the files registered outside the gamedata directory.
  fn list_outside(&self) -> &[XrayOutsideEntries] {
    &[]
  }
}
