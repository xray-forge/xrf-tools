use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use xrf_chunk::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;
use xrf_lz4::Lz4Encoder;

use crate::volume::{ArchiveDataRoot, ArchiveFileDescriptor};
use crate::xrfdb::payload::{XrfdbEncoder, XrfdbPayload, XrfdbPayloadLocation};
use crate::xrfdb::table::XrfdbTableBuilder;
use crate::xrfdb::xrfdb_header::XrfdbHeader;

/// Writes one `.xrfdb` volume: payloads to disk as they come, then the file list.
///
/// The header says where the list is only once [`Self::finish`] has written it, so a volume dropped before that is
/// refused when it is read, not read short of its entries.
pub struct XrfdbVolumeWriter {
  file: BufWriter<File>,
  header: XrfdbHeader,
  /// Where the next payload lands.
  position: u64,
  table: XrfdbTableBuilder,
}

impl XrfdbVolumeWriter {
  /// Creates the volume file at `path`, over any already there, for entries mounted at `mount_prefix` under
  /// `$fs_root$`: empty, or directories each closed by a `\`, as [`crate::ArchiveMetadata::resolve_mount_prefix`] makes
  /// one of an entry point.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a prefix that is not whole directories, and an IO error when the file cannot be
  /// created or written.
  pub fn create(path: impl AsRef<Path>, mount_prefix: &str) -> XrfResult<Self> {
    if !Self::is_mount_prefix(mount_prefix) {
      return Err(XrfError::invalid(format!(
        "archive mount prefix '{mount_prefix}' is not directories each closed by a '\\'"
      )));
    }

    let header: XrfdbHeader = XrfdbHeader::new(
      u32::narrow(XrfdbEncoder::BLOCK_SIZE, "archive block size")?,
      u32::narrow(mount_prefix.len(), "archive mount prefix")?,
    );
    let mut file: BufWriter<File> = BufWriter::new(File::create(path.as_ref())?);

    file.write_all(&header.to_bytes())?;
    file.write_all(mount_prefix.as_bytes())?;

    Ok(Self {
      file,
      position: header.get_payloads_offset(),
      header,
      table: XrfdbTableBuilder::default(),
    })
  }

  /// Writes a file's payload and its row, and returns where the payload lies, for [`Self::write_alias`].
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a directory's or too long, and an IO error when the write fails. The
  /// volume is then not worth finishing.
  pub fn write_entry(&mut self, name: &str, payload: &XrfdbPayload) -> XrfResult<XrfdbPayloadLocation> {
    Self::ensure_file_name(name)?;

    let stored: &[u8] = payload.get_stored();
    let blocks: &[usize] = payload.get_blocks();
    let location: XrfdbPayloadLocation = XrfdbPayloadLocation {
      code: if blocks.is_empty() {
        XrfdbPayloadLocation::CODE_RAW
      } else {
        XrfdbPayloadLocation::CODE_LZ4
      },
      crc: payload.get_crc(),
      offset: self.position,
      size_compressed: stored.len() as u64,
      size_real: payload.get_contents().len() as u64,
      first_block: if blocks.is_empty() {
        0
      } else {
        self.table.push_blocks(blocks)?
      },
    };

    self.table.push_row(name, &location)?;
    self.file.write_all(stored)?;
    self.position += stored.len() as u64;

    Ok(location)
  }

  /// Writes the row of a file whose contents this volume already holds at `location`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a directory's or too long.
  pub fn write_alias(&mut self, name: &str, location: &XrfdbPayloadLocation) -> XrfResult {
    Self::ensure_file_name(name)?;

    self.table.push_row(name, location)
  }

  /// Writes a directory's row, its name closed by a `\`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a file's or too long.
  pub fn write_directory(&mut self, name: &str) -> XrfResult {
    if !ArchiveFileDescriptor::is_directory_name(name) {
      return Err(XrfError::invalid(format!(
        "archive directory '{name}' is not closed by a separator"
      )));
    }

    self.table.push_row(
      name,
      &XrfdbPayloadLocation {
        code: XrfdbPayloadLocation::CODE_RAW,
        crc: 0,
        offset: self.position,
        size_compressed: 0,
        size_real: 0,
        first_block: 0,
      },
    )
  }

  /// The most bytes a volume takes that mounts at `mount_prefix` and holds the rows of `names` without a payload, for
  /// asking what a set repeats in every volume before one exists.
  pub fn measure_rows<'n>(mount_prefix: &str, names: impl IntoIterator<Item = &'n str>) -> u64 {
    XrfdbHeader::SIZE as u64
      + mount_prefix.len() as u64
      + XrfdbTableBuilder::default().get_size()
      + names
        .into_iter()
        .map(|name| XrfdbTableBuilder::measure_row(name, 0))
        .sum::<u64>()
  }

  /// The most bytes the volume takes if it is finished now. The file list is counted unpacked, as how far it shrinks is
  /// known only once it is whole.
  pub(super) fn get_closed_size(&self) -> u64 {
    self.position + self.table.get_size()
  }

  /// The most bytes the volume takes if it is finished once an entry named `name` is written: with its `payload`, or
  /// without one for an alias or a directory.
  pub fn get_closed_size_with(&self, name: &str, payload: Option<&XrfdbPayload>) -> u64 {
    let blocks: usize = payload.map_or(0, |payload| payload.get_blocks().len());
    let stored: usize = payload.map_or(0, |payload| payload.get_stored().len());

    self.get_closed_size() + XrfdbTableBuilder::measure_row(name, blocks) + stored as u64
  }

  /// Writes the file list and points the header at it. Returns the bytes the volume takes.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the file list is 4 GiB or more, and an IO error when a write fails.
  pub fn finish(mut self) -> XrfResult<u64> {
    let table: Vec<u8> = self.table.into_bytes()?;

    // What the LZ4 encoder takes.
    u32::narrow(table.len(), "archive file list")?;

    let compressed: Vec<u8> = Lz4Encoder::new().compress(&table);
    let stored: &[u8] = if compressed.len() < table.len() {
      &compressed
    } else {
      &table
    };

    self.file.write_all(stored)?;

    let header: XrfdbHeader = XrfdbHeader {
      table_offset: self.position,
      table_size_compressed: stored.len() as u64,
      table_size_real: table.len() as u64,
      table_crc: ArchiveFileDescriptor::crc_of(&table),
      ..self.header
    };

    self.file.seek(SeekFrom::Start(0))?;
    self.file.write_all(&header.to_bytes())?;
    self.file.flush()?;

    Ok(self.position + stored.len() as u64)
  }

  /// Whether `prefix` is nothing or whole directories, so that it joins every name at a separator.
  pub(super) fn is_mount_prefix(prefix: &str) -> bool {
    prefix.is_empty() || (prefix.ends_with('\\') && !prefix.contains('/') && ArchiveDataRoot::is_spelled(prefix))
  }

  fn ensure_file_name(name: &str) -> XrfResult {
    if ArchiveFileDescriptor::is_directory_name(name) {
      return Err(XrfError::invalid(format!(
        "archive file '{name}' is named as a directory"
      )));
    }

    Ok(())
  }
}
