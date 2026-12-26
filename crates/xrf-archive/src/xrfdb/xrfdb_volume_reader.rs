use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path, read_exact_at};
use xrf_lz4::Lz4Decoder;

use crate::archive_buffer::new_archive_buffer;
use crate::volume::{ArchiveBlockTable, ArchiveEntryCoding, ArchiveFileDescriptor, ArchiveListing};
use crate::xrfdb::payload::XrfdbPayloadLocation;
use crate::xrfdb::table::XrfdbTableCursor;
use crate::xrfdb::xrfdb_constants::{BLOCK_SIZE_MAX, ENTRIES_SIZE_MAX, XRFDB_VERSION};
use crate::xrfdb::xrfdb_header::XrfdbHeader;
use crate::xrfdb::xrfdb_volume_writer::XrfdbVolumeWriter;

/// Reads the tables of an `.xrfdb` volume, checking every declared size and offset so that payload reads can trust
/// them.
pub(crate) struct XrfdbVolumeReader<'a> {
  path: &'a Path,
  file: &'a File,
  /// Length of the file in bytes.
  size: u64,
}

impl<'a> XrfdbVolumeReader<'a> {
  pub(crate) fn new(path: &'a Path, file: &'a File, size: u64) -> Self {
    Self { path, file, size }
  }

  /// Reads the header and file list of a volume whose magic was already checked.
  ///
  /// # Errors
  ///
  /// Returns an unsupported error for another layout version, an invalid error when the volume is unfinished or
  /// inconsistent, and an IO error when it cannot be read.
  pub(crate) fn read(&self) -> XrfResult<ArchiveListing> {
    let header: XrfdbHeader = self.read_header()?;
    let mount_prefix: String = self.read_mount_prefix(&header)?;
    let table: Vec<u8> = self.read_table(&header)?;
    let mut cursor: XrfdbTableCursor<'_> = XrfdbTableCursor::new(&table);
    let sizes: Vec<u32> = cursor
      .read_block_sizes()
      .map_err(|error| self.new_table_error(&error))?;
    let blocks: ArchiveBlockTable = ArchiveBlockTable::new(header.block_size, sizes);

    Ok(ArchiveListing {
      entries: self.read_entries(&header, cursor, &blocks)?,
      output_root_path: PathBuf::from(&mount_prefix),
      mount_prefix,
      blocks,
    })
  }

  fn read_header(&self) -> XrfResult<XrfdbHeader> {
    let mut bytes: [u8; XrfdbHeader::SIZE] = [0; XrfdbHeader::SIZE];

    if self.size < bytes.len() as u64 {
      return Err(self.new_error("ends inside its header"));
    }

    read_exact_at(self.file, &mut bytes, 0)?;

    let header: XrfdbHeader = XrfdbHeader::from_bytes(&bytes);

    if header.version != XRFDB_VERSION {
      return Err(XrfError::unsupported(format!(
        "archive {} is of version {}, and only version {XRFDB_VERSION} is read: pack it again",
        format_path(self.path),
        header.version
      )));
    }

    if header.table_offset == 0 {
      return Err(self.new_error("was never finished: its header names no file list"));
    }

    if header.block_size == 0 || header.block_size > BLOCK_SIZE_MAX {
      return Err(self.new_error(format!("declares blocks of {} bytes", header.block_size)));
    }

    // The list must end the file, which detects a file cut short or appended to.
    if header.table_offset < header.get_payloads_offset()
      || header.table_offset.checked_add(header.table_size_compressed) != Some(self.size)
    {
      return Err(self.new_error(format!(
        "places its file list of {} bytes at {}, which does not end its {} bytes",
        header.table_size_compressed, header.table_offset, self.size
      )));
    }

    // Within the LZ4 encoder's 4 GiB limit, so a `u32` numbers every row.
    if header.table_size_real > u64::from(u32::MAX)
      || header.table_size_real < header.table_size_compressed
      || header.table_size_real / ArchiveBlockTable::LZ4_EXPANSION_MAX > header.table_size_compressed
    {
      return Err(self.new_error(format!(
        "declares a file list of {} bytes stored in {}",
        header.table_size_real, header.table_size_compressed
      )));
    }

    Ok(header)
  }

  fn read_mount_prefix(&self, header: &XrfdbHeader) -> XrfResult<String> {
    // Within the file: the list starts after the prefix and ends the file.
    let bytes: Vec<u8> = self.read_bytes(XrfdbHeader::SIZE as u64, u64::from(header.mount_prefix_size))?;

    String::from_utf8(bytes)
      .ok()
      .filter(|prefix| XrfdbVolumeWriter::is_mount_prefix(prefix))
      .ok_or_else(|| self.new_error("has a mount prefix that is not whole directories"))
  }

  /// Reads the unpacked file list and checks its CRC32, since a corrupt name would otherwise show only as a missing
  /// file.
  fn read_table(&self, header: &XrfdbHeader) -> XrfResult<Vec<u8>> {
    let stored: Vec<u8> = self.read_bytes(header.table_offset, header.table_size_compressed)?;
    let table: Vec<u8> = if header.table_size_real == header.table_size_compressed {
      stored
    } else {
      let mut table: Vec<u8> = Self::new_buffer(header.table_size_real)?;
      let written: usize = Lz4Decoder::decompress_into(&stored, &mut table)
        .map_err(|error| self.new_error(format!("has a file list that does not decompress: {error}")))?;

      if written != table.len() {
        return Err(self.new_error(format!(
          "has a file list of {written} bytes, and its header records {}",
          table.len()
        )));
      }

      table
    };

    if ArchiveFileDescriptor::crc_of(&table) != header.table_crc {
      return Err(self.new_error("has a file list that fails its checksum"));
    }

    Ok(table)
  }

  fn read_entries(
    &self,
    header: &XrfdbHeader,
    mut cursor: XrfdbTableCursor<'_>,
    blocks: &ArchiveBlockTable,
  ) -> XrfResult<Vec<ArchiveFileDescriptor>> {
    let mut entries: Vec<ArchiveFileDescriptor> = Vec::new();
    let mut left_compressed: u64 = ENTRIES_SIZE_MAX;
    let mut left_real: u64 = ENTRIES_SIZE_MAX;

    while !cursor.is_empty() {
      let location: XrfdbPayloadLocation = cursor.read_location().map_err(|error| self.new_table_error(&error))?;
      let name: Arc<str> = Arc::from(cursor.read_name().map_err(|error| self.new_table_error(&error))?);
      // In range: the list is under 4 GiB, and a row takes more than one byte.
      let entry: ArchiveFileDescriptor = ArchiveFileDescriptor::new(
        location.crc,
        name,
        location.offset,
        location.size_compressed,
        location.size_real,
      )
      .coded_as(location.get_coding(), location.first_block)
      .at_row(entries.len() as u32);

      self.ensure_placed(header, &entry, blocks)?;

      (left_compressed, left_real) = left_compressed
        .checked_sub(entry.size_compressed)
        .zip(left_real.checked_sub(entry.size_real))
        .ok_or_else(|| self.new_error(format!("holds entries of more than {ENTRIES_SIZE_MAX} bytes together")))?;

      entries.push(entry);
    }

    Ok(entries)
  }

  /// Checks that an entry's bytes lie between the header and the file list, and that its sizes match its coding. An
  /// unknown coding is checked for its place only.
  fn ensure_placed(
    &self,
    header: &XrfdbHeader,
    entry: &ArchiveFileDescriptor,
    blocks: &ArchiveBlockTable,
  ) -> XrfResult {
    let is_within: bool = entry.offset >= header.get_payloads_offset()
      && entry
        .offset
        .checked_add(entry.size_compressed)
        .is_some_and(|end| end <= header.table_offset);

    if !is_within {
      return Err(self.new_error(format!(
        "places entry '{}' of {} bytes at {}, outside its payloads",
        entry.name, entry.size_compressed, entry.offset
      )));
    }

    match entry.coding {
      ArchiveEntryCoding::Raw if entry.size_real != entry.size_compressed => Err(self.new_error(format!(
        "stores entry '{}' raw, of {} bytes in {}",
        entry.name, entry.size_real, entry.size_compressed
      ))),
      ArchiveEntryCoding::Lz4 => blocks
        .ensure_describes(entry)
        .map_err(|error| self.new_table_error(&error)),
      ArchiveEntryCoding::Raw | ArchiveEntryCoding::Lzo | ArchiveEntryCoding::Unknown(_) => Ok(()),
    }
  }

  /// Reads a range that was already checked against the file's length.
  fn read_bytes(&self, offset: u64, size: u64) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Self::new_buffer(size)?;

    read_exact_at(self.file, &mut bytes, offset)?;

    Ok(bytes)
  }

  fn new_buffer(size: u64) -> XrfResult<Vec<u8>> {
    new_archive_buffer(
      usize::try_from(size).map_err(|_| XrfError::invalid(format!("cannot hold {size} bytes of an archive")))?,
      "an archive file list",
    )
  }

  fn new_table_error(&self, error: &XrfError) -> XrfError {
    self.new_error(format!("has a malformed file list: {error}"))
  }

  fn new_error(&self, problem: impl Display) -> XrfError {
    XrfError::invalid(format!("archive {} {problem}", format_path(self.path)))
  }
}
