use std::io::ErrorKind::UnexpectedEof;
use std::io::{Cursor, Read};
use std::path::Path;
use std::sync::Arc;

use xrf_chunk::XrayRead;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_lzhuf::LzhufDecoder;
use xrf_text::XrayEncoding;

use crate::volume::ArchiveFileDescriptor;
use crate::volume::archive_constants::{DESCRIPTOR_ROW_FIELDS_SIZE, MAXIMUM_ENTRY_NAME_SIZE};
use crate::volume::name_table::archive_header_cipher::ArchiveHeaderCipher;
use crate::volume::name_table::archive_name_table_coding::ArchiveNameTableCoding;

/// A volume's name table as stored, with how it is coded, read into entries once the whole volume has been walked.
pub(crate) struct ArchiveNameTable {
  stored: Vec<u8>,
  coding: ArchiveNameTableCoding,
}

impl ArchiveNameTable {
  pub(crate) fn new(stored: Vec<u8>, coding: ArchiveNameTableCoding) -> Self {
    Self { stored, coding }
  }

  /// The same table taken for Shadow of Chornobyl's, as `CLocatorAPI::LoadArchive` takes one in a volume with no
  /// metadata other than an `.xdb`: only a compressed table is deciphered, so a plain one stays plain.
  pub(crate) fn into_enciphered(self) -> Self {
    match self.coding {
      ArchiveNameTableCoding::Compressed => Self {
        coding: ArchiveNameTableCoding::Enciphered,
        ..self
      },
      ArchiveNameTableCoding::Plain | ArchiveNameTableCoding::Enciphered => self,
    }
  }

  /// The entries the table lists, in the order its rows stand.
  ///
  /// An enciphered table is read under the first key that decompresses it and reads whole, the order the engine tries
  /// them in, and one neither key opens is refused, as the engine refuses it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the table does not decompress, a row is malformed, or no key opens an enciphered
  /// table, naming the volume at `path`.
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

    // No plain read after the keys: a table neither of them opens fails `CLocatorAPI::LoadArchive`, so the volume is
    // not one the game reads, whatever a plain read would make of it.
    Err(XrfError::invalid(format!(
      "archive {} has no metadata, so its compressed name table is taken as enciphered, and neither release's key \
       opens it{}",
      format_path(path),
      first_error.map(|error| format!(": {error}")).unwrap_or_default()
    )))
  }

  /// The entries of a plain table, one per row.
  fn read_rows(table: &[u8]) -> XrfResult<Vec<ArchiveFileDescriptor>> {
    let mut reader: Cursor<&[u8]> = Cursor::new(table);
    let mut entries: Vec<ArchiveFileDescriptor> = Vec::new();
    let mut name_buffer: [u8; MAXIMUM_ENTRY_NAME_SIZE] = [0u8; MAXIMUM_ENTRY_NAME_SIZE];

    loop {
      let header_size: u16 = match reader.read_u16() {
        Ok(data) => data,
        Err(error) if error.kind() == UnexpectedEof => break,
        Err(error) => return Err(error.into()),
      };

      let size_real: u32 = reader.read_u32()?;
      let size_compressed: u32 = reader.read_u32()?;
      let crc: u32 = reader.read_u32()?;

      // Checked: a corrupt header smaller than its own fixed prefix must be an error, not an underflow.
      let name_size: u16 = header_size.checked_sub(DESCRIPTOR_ROW_FIELDS_SIZE).ok_or_else(|| {
        XrfError::invalid(format!(
          "archive entry header declares {header_size} bytes, under its fixed {DESCRIPTOR_ROW_FIELDS_SIZE}-byte prefix"
        ))
      })?;

      // Strictly under the buffer: the engine reads a name into it and terminates it, so a full one has no room.
      if usize::from(name_size) >= MAXIMUM_ENTRY_NAME_SIZE {
        return Err(XrfError::invalid(format!(
          "archive entry name declares {name_size} bytes, more than the engine's {MAXIMUM_ENTRY_NAME_SIZE}-byte buffer \
           holds with its terminator"
        )));
      }

      let name_bytes: &mut [u8] = &mut name_buffer[..usize::from(name_size)];

      reader.read_exact(name_bytes)?;

      let offset: u32 = reader.read_u32()?;
      let name: Arc<str> = Arc::from(XrayEncoding::WINDOWS_1251.decode_field(name_bytes)?);

      entries.push(ArchiveFileDescriptor::new(
        crc,
        name,
        offset,
        size_compressed,
        size_real,
      ));
    }

    Ok(entries)
  }
}
