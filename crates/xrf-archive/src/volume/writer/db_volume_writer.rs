use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use xrf_chunk::{CHUNK_HEADER_SIZE, CHUNK_SIZE_FIELD_SIZE, FormatWidth};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;
use xrf_text::XrayEncoding;

use crate::volume::ArchiveFileDescriptor;
use crate::volume::archive_constants::{CHUNK_ID_DATA, CHUNK_ID_METADATA};
use crate::volume::writer::{ArchiveDescriptorTable, DbPayload, DbPayloadLocation, DescriptorName};

/// Writes one `.db` volume as the engine reads it: the header chunk, payloads to disk as they come, then the descriptor
/// table.
///
/// The data chunk's size is patched in by [`Self::finish`], so a volume dropped before that is not one the engine
/// mounts.
pub struct DbVolumeWriter {
  file: BufWriter<File>,
  /// Bytes before the first payload.
  opening: u64,
  is_headed: bool,
  /// Where the next payload lands, which is what descriptor offsets record.
  position: u64,
  descriptors: ArchiveDescriptorTable,
}

impl DbVolumeWriter {
  /// Cheapest row an entry can cost: the leading size field, the numeric fields, and a one-character name.
  pub const ROW_SIZE_MIN: u64 = ArchiveDescriptorTable::ROW_SIZE_MIN;

  /// Creates the volume file at `path`, over any already there, opening with `header` as chunk 666 where one is given:
  /// the `[header]` text the engine reads the entry point from.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a header that is not windows-1251, and an IO error when the file cannot be created
  /// or written.
  pub fn create(path: impl AsRef<Path>, header: Option<&str>) -> XrfResult<Self> {
    let header: Option<Vec<u8>> = header.map(Self::encode_header).transpose()?;
    let mut file: BufWriter<File> = BufWriter::new(File::create(path.as_ref())?);

    if let Some(header) = &header {
      file.write_all(&CHUNK_ID_METADATA.to_le_bytes())?;
      file.write_all(&u32::narrow(header.len(), "archive header chunk")?.to_le_bytes())?;
      file.write_all(header)?;
    }

    // The data chunk's size is only known once every payload is in, so leave room and patch it later.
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

  /// Writes a file's payload and its row, and returns where the payload lies, for [`Self::write_alias`]. A stored
  /// payload is written from the bytes given, never a copy, which would double the largest entry's memory.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a directory's or not one the engine reads, or the volume passes the 4 GiB
  /// its offsets address, and an IO error when the write fails. The volume is then not worth finishing.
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

  /// Writes the row of a file whose contents this volume already holds at `location`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is a directory's or not one the engine reads.
  pub fn write_alias(&mut self, name: &str, location: &DbPayloadLocation) -> XrfResult {
    Self::ensure_file_name(name)?;

    self.descriptors.push_entry(&DescriptorName::encode(name)?, location);

    Ok(())
  }

  /// Writes a directory's row, its name closed by a `\`: `CLocatorAPI` tells an archived directory by that delimiter,
  /// not by its empty payload.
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

  /// The most bytes a volume takes that opens with `header` and holds the rows of `names` without a payload, for
  /// asking what a set repeats in every volume before one exists.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a header that is not windows-1251 or a name no row can record.
  pub fn measure_rows<'n>(header: Option<&str>, names: impl IntoIterator<Item = &'n str>) -> XrfResult<u64> {
    let header: Option<Vec<u8>> = header.map(Self::encode_header).transpose()?;
    let mut rows: u64 = 0;

    for name in names {
      rows += DescriptorName::encode(name)?.get_row_size();
    }

    Ok(Self::measure_closed(Self::measure_opening(header.as_deref()), rows))
  }

  /// The most bytes the volume takes if it is finished once an entry named `name` is written: with its `payload`, or
  /// without one for an alias or a directory.
  ///
  /// The descriptor chunk is counted as the plain table, which the written one never exceeds, so this is an upper bound
  /// on a coded length nothing can know before the table is whole.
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

  /// Writes the descriptor table and patches the data chunk's size. Returns the bytes the volume takes.
  ///
  /// A headed volume's table is LZHUF-compressed where that shrinks it; a headless one's stays plain, as
  /// `CLocatorAPI::LoadArchive` takes a compressed table there for an enciphered one.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the payloads pass what the data chunk's size declares, and an IO error when a
  /// write fails.
  pub fn finish(mut self) -> XrfResult<u64> {
    // Everything past the opening is payload, since the descriptor chunk has yet to be written.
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

  /// Bytes a volume holds the moment it opens: the optional header chunk, then the data chunk's id and blank size.
  fn measure_opening(header: Option<&[u8]>) -> u64 {
    header.map_or(0, |header| CHUNK_HEADER_SIZE + header.len() as u64) + CHUNK_HEADER_SIZE
  }

  /// Bytes a volume occupies once closed, from how far its payloads reach and how large its plain table is.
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
