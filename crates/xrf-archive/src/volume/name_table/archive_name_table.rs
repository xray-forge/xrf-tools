use std::path::Path;
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_lzhuf::LzhufDecoder;
use xrf_text::XrayEncoding;

use crate::volume::ArchiveFileDescriptor;
use crate::volume::archive_constants::{DESCRIPTOR_ROW_FIELDS_SIZE, MAXIMUM_ENTRY_NAME_SIZE};
use crate::volume::name_table::archive_header_cipher::ArchiveHeaderCipher;
use crate::volume::name_table::archive_name_table_coding::ArchiveNameTableCoding;

/// Name table of a volume as stored, with its coding.
pub(crate) struct ArchiveNameTable {
  stored: Vec<u8>,
  coding: ArchiveNameTableCoding,
}

impl ArchiveNameTable {
  pub(crate) fn new(stored: Vec<u8>, coding: ArchiveNameTableCoding) -> Self {
    Self { stored, coding }
  }

  /// Marks a compressed table as enciphered; a plain one stays plain.
  ///
  /// `CLocatorAPI::LoadArchive` deciphers the compressed table of a volume without metadata, except in an `.xdb`.
  pub(crate) fn into_enciphered(self) -> Self {
    match self.coding {
      ArchiveNameTableCoding::Compressed => Self {
        coding: ArchiveNameTableCoding::Enciphered,
        ..self
      },
      ArchiveNameTableCoding::Plain | ArchiveNameTableCoding::Enciphered => self,
    }
  }

  /// Reads the entries of the table in row order, trying the keys of an enciphered one in the engine's order.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the table does not decompress, a row is malformed, or no key opens an enciphered
  /// table, which names the volume at `path`.
  pub(crate) fn read_entries(&self, path: &Path) -> XrfResult<Vec<ArchiveFileDescriptor>> {
    match self.coding {
      ArchiveNameTableCoding::Plain => Self::read_rows(&self.stored),
      ArchiveNameTableCoding::Compressed => Self::read_rows(&LzhufDecoder::decompress(&self.stored)?),
      ArchiveNameTableCoding::Enciphered => self.read_enciphered(path),
    }
  }

  fn read_enciphered(&self, path: &Path) -> XrfResult<Vec<ArchiveFileDescriptor>> {
    let mut first_error: Option<XrfError> = None;

    for cipher in ArchiveHeaderCipher::ALL {
      match LzhufDecoder::decompress(&cipher.decode(&self.stored)).and_then(|table| Self::read_rows(&table)) {
        Ok(entries) => return Ok(entries),
        Err(error) => {
          first_error.get_or_insert(error);
        }
      }
    }

    // Not retried as a plain compressed table, because `CLocatorAPI::LoadArchive` fails on a table neither key opens.
    Err(XrfError::invalid(format!(
      "archive {} has no metadata, so its compressed name table is taken as enciphered, and neither release's key \
       opens it{}",
      format_path(path),
      first_error.map(|error| format!(": {error}")).unwrap_or_default()
    )))
  }

  /// Reads the rows of a plain table.
  fn read_rows(table: &[u8]) -> XrfResult<Vec<ArchiveFileDescriptor>> {
    let mut rest: &[u8] = table;
    let mut entries: Vec<ArchiveFileDescriptor> = Vec::new();

    // Read until nothing is left, as `CLocatorAPI::LoadArchive` does, so trailing bytes are a cut-off row and an error.
    while !rest.is_empty() {
      let header_size: u16 = u16::from_le_bytes(Self::take(&mut rest)?);
      let size_real: u32 = u32::from_le_bytes(Self::take(&mut rest)?);
      let size_compressed: u32 = u32::from_le_bytes(Self::take(&mut rest)?);
      let crc: u32 = u32::from_le_bytes(Self::take(&mut rest)?);

      // Checked, because a corrupt row can declare less than its fixed fields.
      let name_size: u16 = header_size.checked_sub(DESCRIPTOR_ROW_FIELDS_SIZE).ok_or_else(|| {
        XrfError::invalid(format!(
          "archive entry header declares {header_size} bytes, under its fixed {DESCRIPTOR_ROW_FIELDS_SIZE}-byte prefix"
        ))
      })?;

      // A name as long as the engine's buffer leaves no room for its terminator.
      if usize::from(name_size) >= MAXIMUM_ENTRY_NAME_SIZE {
        return Err(XrfError::invalid(format!(
          "archive entry name declares {name_size} bytes, more than the engine's {MAXIMUM_ENTRY_NAME_SIZE}-byte buffer \
           holds with its terminator"
        )));
      }

      let (name_bytes, tail): (&[u8], &[u8]) = rest
        .split_at_checked(usize::from(name_size))
        .ok_or_else(Self::new_truncated_error)?;

      rest = tail;

      let offset: u32 = u32::from_le_bytes(Self::take(&mut rest)?);
      let name: Arc<str> = Arc::from(XrayEncoding::WINDOWS_1251.decode_field_borrowed(name_bytes)?.as_ref());

      // In range: a table comes from one chunk, whose size is a `u32`.
      let row: u32 = entries.len() as u32;

      entries.push(
        ArchiveFileDescriptor::new(
          crc,
          name,
          u64::from(offset),
          u64::from(size_compressed),
          u64::from(size_real),
        )
        .at_row(row),
      );
    }

    Ok(entries)
  }

  /// Takes the next `N` bytes of a row off the front of `rest`.
  fn take<const N: usize>(rest: &mut &[u8]) -> XrfResult<[u8; N]> {
    let (field, tail): (&[u8; N], &[u8]) = rest.split_first_chunk::<N>().ok_or_else(Self::new_truncated_error)?;

    *rest = tail;

    Ok(*field)
  }

  fn new_truncated_error() -> XrfError {
    XrfError::invalid("archive name table ends inside a row")
  }
}
