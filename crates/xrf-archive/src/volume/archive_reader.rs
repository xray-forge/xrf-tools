use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xray_archive::{ArchiveMetadata, DbVolume};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, Metadata, format_path};

use crate::volume::{
  ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveListing, ArchiveVolumeContents,
  ArchiveVolumeFormat,
};
use crate::xrfdb::{XRFDB_MAGIC, XrfdbVolumeReader};

/// Reads one archive volume: a `.db` one through [`DbVolume`], an `.xrfdb` one through [`XrfdbVolumeReader`].
pub(crate) struct ArchiveReader {
  path: PathBuf,
  file: File,
}

impl ArchiveReader {
  /// Opens a volume.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened.
  pub(crate) fn from_path(path: impl AsRef<Path>) -> XrfResult<Self> {
    let path: &Path = path.as_ref();

    match File::open(path) {
      Ok(file) => Ok(Self {
        file,
        path: path.into(),
      }),
      Err(error) => Err(XrfError::io(
        format!("Failed to read archive file {}, {error}", format_path(path)),
        error.kind(),
      )),
    }
  }

  /// Reads the descriptor and entries of a volume. A volume whose extension names neither format is read as `.db`.
  ///
  /// A malformed volume is always an error and never a panic, so a caller can skip or report it.
  ///
  /// # Errors
  ///
  /// Returns an error when the volume cannot be read, starts as the other format, declares sizes past its end, lacks or
  /// repeats its name table or metadata chunk, or has a name table that does not decode.
  pub(crate) fn read_archive(&mut self) -> XrfResult<ArchiveVolumeContents> {
    let metadata: Metadata = self.file.metadata()?;
    let format: ArchiveVolumeFormat = ArchiveVolumeFormat::of_path(&self.path).unwrap_or(ArchiveVolumeFormat::Db);

    self.ensure_format(format)?;

    let ArchiveListing {
      mount_prefix,
      output_root_path,
      entries,
      blocks,
    } = match format {
      ArchiveVolumeFormat::Db => self.read_db()?,
      ArchiveVolumeFormat::Xrfdb => XrfdbVolumeReader::new(&self.path, &self.file, metadata.len()).read()?,
    };

    // Summed before merging, because these totals count every entry of the volume, shadowed ones included.
    let size_compressed: u64 = entries.iter().map(|entry| entry.size_compressed).sum();
    let size_real: u64 = entries.iter().map(|entry| entry.size_real).sum();

    Ok(ArchiveVolumeContents {
      descriptor: ArchiveDescriptor {
        created_at: Self::timestamp_millis(metadata.created().ok()),
        entries: entries.len(),
        format,
        modified_at: Self::timestamp_millis(metadata.modified().ok()),
        output_root_path,
        mount_prefix,
        path: self.path.clone(),
        size_compressed,
        size_real,
      },
      entries,
      blocks,
    })
  }

  /// Refuses a volume that starts as the other format, and rewinds the file.
  fn ensure_format(&mut self, format: ArchiveVolumeFormat) -> XrfResult {
    let mut magic: Vec<u8> = Vec::with_capacity(XRFDB_MAGIC.len());

    (&self.file).take(XRFDB_MAGIC.len() as u64).read_to_end(&mut magic)?;
    self.file.rewind()?;

    match (format, magic == XRFDB_MAGIC) {
      (ArchiveVolumeFormat::Db, true) => Err(XrfError::invalid(format!(
        "archive {} holds an xrfdb volume, and its extension names another format",
        format_path(&self.path)
      ))),
      (ArchiveVolumeFormat::Xrfdb, false) => Err(XrfError::invalid(format!(
        "archive {} is named as an xrfdb volume, and does not start as one",
        format_path(&self.path)
      ))),
      (ArchiveVolumeFormat::Db, false) | (ArchiveVolumeFormat::Xrfdb, true) => Ok(()),
    }
  }

  /// Reads a `.db` volume and converts its rows.
  fn read_db(&self) -> XrfResult<ArchiveListing> {
    let volume: DbVolume = DbVolume::read_from_path(&self.path)?;
    let entry_point: Option<&str> = volume.entry_point.as_deref();

    Ok(ArchiveListing {
      mount_prefix: ArchiveMetadata::resolve_mount_prefix(entry_point),
      output_root_path: entry_point
        .map(|entry_point| PathBuf::from(ArchiveMetadata::strip_root_alias(entry_point)))
        .unwrap_or_default(),
      entries: volume.entries.into_iter().map(ArchiveFileDescriptor::from).collect(),
      blocks: ArchiveBlockTable::default(),
    })
  }

  fn timestamp_millis(timestamp: Option<SystemTime>) -> Option<u64> {
    timestamp?
      .duration_since(UNIX_EPOCH)
      .ok()
      .and_then(|duration| u64::try_from(duration.as_millis()).ok())
  }
}
