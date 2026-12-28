use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use xrf_bytes::FormatWidth;
use xrf_chunk::{CHUNK_HEADER_SIZE, CHUNK_SIZE_FIELD_SIZE};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;
use xrf_text::XrayEncoding;

use crate::volume::ArchiveFileDescriptor;
use crate::volume::archive_constants::{CHUNK_ID_DATA, CHUNK_ID_METADATA};
use crate::volume::writer::{ArchiveDescriptorTable, DbPayload, DbPayloadLocation, DescriptorName};

/// Writes one `.db` volume: the header chunk, the payloads as they come, then the descriptor table.
///
/// [`Self::finish`] fills in the size of the data chunk. The engine does not mount a volume dropped before that.
pub struct DbVolumeWriter {
  file: BufWriter<File>,
  /// Bytes before the first payload.
  opening: u64,
  is_headed: bool,
  /// Offset of the next payload in the volume.
  position: u64,
  descriptors: ArchiveDescriptorTable,
}

impl DbVolumeWriter {
  /// Smallest size of a descriptor row in bytes: the size field, the numeric fields and a one-character name.
  pub const ROW_SIZE_MIN: u64 = ArchiveDescriptorTable::ROW_SIZE_MIN;

  /// Creates the volume file at `path`, replacing an existing one, with the `[header]` text of `header` as chunk 666.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a header that is not Windows-1251, and an IO error when the file cannot be created or
  /// written.
  pub fn create(path: impl AsRef<Path>, header: Option<&str>) -> XrfResult<Self> {
    let header: Option<Vec<u8>> = header.map(Self::encode_header).transpose()?;
    let mut file: BufWriter<File> = BufWriter::new(File::create(path.as_ref())?);

    if let Some(header) = &header {
      file.write_all(&CHUNK_ID_METADATA.to_le_bytes())?;
      file.write_all(&u32::narrow(header.len(), "archive header chunk")?.to_le_bytes())?;
      file.write_all(header)?;
    }

    // The size of the data chunk is left blank until `finish` knows it.
    file.write_all(&CHUNK_ID_DATA.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;

    let opening: u64 = Self::measure_opening(header.as_deref());

    Ok(Self {
      file,
      opening,
      is_headed: header.is_some(),
      position: opening,
      descriptors: ArchiveDescriptorTable::default(),
    })
  }

  /// Writes the payload and row of a file, and returns the payload's location for [`Self::write_alias`].
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a directory's or not one the engine reads, or the payload ends past 4
  /// GiB, and an IO error when writing fails. The volume must then be discarded.
  pub fn write_entry(&mut self, name: &str, payload: &DbPayload<'_>) -> XrfResult<DbPayloadLocation> {
    Self::ensure_file_name(name)?;

    let row: DescriptorName = DescriptorName::encode(name)?;
    let location: DbPayloadLocation = DbPayloadLocation {
      size_real: payload.size_real,
      size_compressed: u32::narrow(payload.stored.len(), "archive entry payload")?,
      crc: payload.crc,
      offset: Self::narrow_position(self.position)?,
    };

    self.file.write_all(payload.stored)?;
    self.position += payload.stored.len() as u64;
    self.descriptors.push_entry(&row, &location);

    Ok(location)
  }

  /// Writes the row of a file whose contents the volume already holds at `location`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a directory's or not one the engine reads.
  pub fn write_alias(&mut self, name: &str, location: &DbPayloadLocation) -> XrfResult {
    Self::ensure_file_name(name)?;

    self.descriptors.push_entry(&DescriptorName::encode(name)?, location);

    Ok(())
  }

  /// Writes the row of a directory, whose name must end in a separator.
  ///
  /// `CLocatorAPI` recognizes an archived directory by that separator, not by its empty payload.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a file's or not one the engine reads.
  pub fn write_directory(&mut self, name: &str) -> XrfResult {
    if !ArchiveFileDescriptor::is_directory_name(name) {
      return Err(XrfError::invalid(format!(
        "archive directory '{name}' is not closed by a separator"
      )));
    }

    self
      .descriptors
      .push_entry(&DescriptorName::encode(name)?, &DbPayloadLocation::DIRECTORY);

    Ok(())
  }

  /// Returns the most bytes a finished volume takes with `header` and the rows of `names`, without any payload.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a header that is not Windows-1251 or a name no row can record.
  pub fn measure_rows<'n>(header: Option<&str>, names: impl IntoIterator<Item = &'n str>) -> XrfResult<u64> {
    let header: Option<Vec<u8>> = header.map(Self::encode_header).transpose()?;
    let mut rows: u64 = 0;

    for name in names {
      rows += DescriptorName::encode(name)?.get_row_size();
    }

    Ok(Self::measure_closed(Self::measure_opening(header.as_deref()), rows))
  }

  /// Returns the most bytes the volume takes when finished right after an entry `name`, with `payload`, or `None` for
  /// an alias or a directory.
  ///
  /// This is an upper bound: it counts the descriptor table uncompressed.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a name no row can record.
  pub fn get_closed_size_with(&self, name: &str, payload: Option<&DbPayload<'_>>) -> XrfResult<u64> {
    let stored: usize = payload.map_or(0, |payload| payload.stored.len());

    Ok(Self::measure_closed(
      self.position + stored as u64,
      self.descriptors.get_size() + DescriptorName::encode(name)?.get_row_size(),
    ))
  }

  /// Writes the descriptor table, fills in the size of the data chunk, and returns the size of the volume in bytes.
  ///
  /// The table is LZHUF-compressed when that is smaller, but only in a volume with a header: `CLocatorAPI::LoadArchive`
  /// takes a compressed table without one as enciphered.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the payloads exceed the 32-bit size of the data chunk, and an IO error when writing
  /// fails.
  pub fn finish(mut self) -> XrfResult<u64> {
    // Everything after the opening is payload, as the descriptor chunk is not written yet.
    let data_size: u32 = Self::narrow_position(self.position - self.opening)?;

    self.position += if self.is_headed {
      self.descriptors.write_to(&mut self.file)?
    } else {
      self.descriptors.write_plain_to(&mut self.file)?
    };

    self.file.seek(SeekFrom::Start(self.opening - CHUNK_SIZE_FIELD_SIZE))?;
    self.file.write_all(&data_size.to_le_bytes())?;
    self.file.flush()?;

    Ok(self.position)
  }

  /// Returns the bytes before the first payload: the optional header chunk, then the id and size of the data chunk.
  fn measure_opening(header: Option<&[u8]>) -> u64 {
    header.map_or(0, |header| CHUNK_HEADER_SIZE + header.len() as u64) + CHUNK_HEADER_SIZE
  }

  /// Returns the size of a finished volume whose payloads end at `position`, with an uncompressed table.
  fn measure_closed(position: u64, table_size: u64) -> u64 {
    position + CHUNK_HEADER_SIZE + table_size
  }

  fn encode_header(header: &str) -> XrfResult<Vec<u8>> {
    XrayEncoding::WINDOWS_1251
      .encode(header)
      .map_err(|error| XrfError::invalid(format!("Failed to encode archive header as windows-1251: {error}")))
  }

  fn narrow_position(position: u64) -> XrfResult<u32> {
    u32::try_from(position).map_err(|_| {
      XrfError::invalid(format!(
        "Volume grew past {} bytes, which an entry offset cannot address",
        u32::MAX
      ))
    })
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
