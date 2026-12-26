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

/// Writes one `.xrfdb` volume: the payloads as they come, then the file list.
///
/// [`Self::finish`] records the list's offset in the header. A volume dropped before that is refused when read.
pub struct XrfdbVolumeWriter {
  file: BufWriter<File>,
  header: XrfdbHeader,
  /// Offset of the next payload in the volume.
  position: u64,
  table: XrfdbTableBuilder,
}

impl XrfdbVolumeWriter {
  /// Creates the volume file at `path`, replacing an existing one, for entries mounted at `mount_prefix` under
  /// `$fs_root$`.
  ///
  /// The prefix is empty or directories each ending in `\`, as [`crate::ArchiveMetadata::resolve_mount_prefix`]
  /// returns.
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

  /// Writes the payload and row of a file, and returns the payload's location for [`Self::write_alias`].
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a directory's or too long, and an IO error when writing fails. The
  /// volume must then be discarded.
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

  /// Writes the row of a file whose contents the volume already holds at `location`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a directory's or too long.
  pub fn write_alias(&mut self, name: &str, location: &XrfdbPayloadLocation) -> XrfResult {
    Self::ensure_file_name(name)?;

    self.table.push_row(name, location)
  }

  /// Writes the row of a directory, whose name must end in a separator.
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

  /// Returns the most bytes a finished volume takes with `mount_prefix` and the rows of `names`, without any payload.
  pub fn measure_rows<'n>(mount_prefix: &str, names: impl IntoIterator<Item = &'n str>) -> u64 {
    XrfdbHeader::SIZE as u64
      + mount_prefix.len() as u64
      + XrfdbTableBuilder::default().get_size()
      + names
        .into_iter()
        .map(|name| XrfdbTableBuilder::measure_row(name, 0))
        .sum::<u64>()
  }

  /// Returns the most bytes the volume takes when finished now, counting the file list uncompressed.
  pub(super) fn get_closed_size(&self) -> u64 {
    self.position + self.table.get_size()
  }

  /// Returns the most bytes the volume takes when finished right after an entry `name`, with `payload`, or `None` for
  /// an alias or a directory.
  pub fn get_closed_size_with(&self, name: &str, payload: Option<&XrfdbPayload>) -> u64 {
    let blocks: usize = payload.map_or(0, |payload| payload.get_blocks().len());
    let stored: usize = payload.map_or(0, |payload| payload.get_stored().len());

    self.get_closed_size() + XrfdbTableBuilder::measure_row(name, blocks) + stored as u64
  }

  /// Writes the file list, records it in the header, and returns the size of the volume in bytes.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the file list is 4 GiB or more, and an IO error when writing fails.
  pub fn finish(mut self) -> XrfResult<u64> {
    let table: Vec<u8> = self.table.into_bytes()?;

    // The LZ4 encoder takes at most 4 GiB.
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

  /// Returns whether `prefix` is empty or whole directories, so that any name can be joined to it.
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
