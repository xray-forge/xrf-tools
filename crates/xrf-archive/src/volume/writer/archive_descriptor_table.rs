use std::borrow::Cow;
use std::io::Write;

use xrf_bytes::FormatWidth;
use xrf_chunk::{CHUNK_HEADER_SIZE, CHUNK_ID_COMPRESSED_MASK};
use xrf_error::XrfResult;
use xrf_lzhuf::LzhufEncoder;

use crate::volume::archive_constants::{
  CHUNK_ID_FILE_DESCRIPTORS, DESCRIPTOR_ROW_FIELDS_SIZE, DESCRIPTOR_ROW_SIZE_FIELD_SIZE,
};
use crate::volume::writer::{DbPayloadLocation, DescriptorName};

/// Descriptor rows of a volume, written as chunk 1.
#[derive(Default)]
pub(super) struct ArchiveDescriptorTable {
  rows: Vec<u8>,
}

impl ArchiveDescriptorTable {
  /// Smallest size of a row in bytes: the size field, the numeric fields and a one-character name.
  pub(super) const ROW_SIZE_MIN: u64 = DESCRIPTOR_ROW_SIZE_FIELD_SIZE as u64 + DESCRIPTOR_ROW_FIELDS_SIZE as u64 + 1;

  /// Appends the row of a file or directory.
  pub(super) fn push_entry(&mut self, name: &DescriptorName, location: &DbPayloadLocation) {
    self.rows.extend_from_slice(&name.declared_size.to_le_bytes());
    self.rows.extend_from_slice(&location.size_real.to_le_bytes());
    self.rows.extend_from_slice(&location.size_compressed.to_le_bytes());
    self.rows.extend_from_slice(&location.crc.to_le_bytes());
    self.rows.extend_from_slice(&name.encoded);
    self.rows.extend_from_slice(&location.offset.to_le_bytes());
  }

  /// Returns the size of the uncompressed table in bytes.
  pub(super) fn get_size(&self) -> u64 {
    self.rows.len() as u64
  }

  /// Writes the table as chunk 1, compressed when that is smaller, and returns the bytes written.
  pub(super) fn write_to(&self, writer: &mut impl Write) -> XrfResult<u64> {
    let (chunk_id, payload): (u32, Cow<'_, [u8]>) = self.to_chunk()?;

    Self::write_chunk(writer, chunk_id, &payload)
  }

  /// Writes the table as chunk 1 uncompressed, for a volume without metadata, and returns the bytes written.
  ///
  /// `CLocatorAPI::LoadArchive` takes a compressed table there as enciphered and cannot read it.
  pub(super) fn write_plain_to(&self, writer: &mut impl Write) -> XrfResult<u64> {
    Self::write_chunk(writer, CHUNK_ID_FILE_DESCRIPTORS, &self.rows)
  }

  fn write_chunk(writer: &mut impl Write, chunk_id: u32, payload: &[u8]) -> XrfResult<u64> {
    writer.write_all(&chunk_id.to_le_bytes())?;
    writer.write_all(&u32::narrow(payload.len(), "archive descriptor chunk")?.to_le_bytes())?;
    writer.write_all(payload)?;

    Ok(CHUNK_HEADER_SIZE + payload.len() as u64)
  }

  /// Returns the id and payload of chunk 1, LZHUF-compressed only when that is smaller.
  fn to_chunk(&self) -> XrfResult<(u32, Cow<'_, [u8]>)> {
    if self.rows.is_empty() {
      return Ok((CHUNK_ID_FILE_DESCRIPTORS, Cow::Borrowed(&self.rows)));
    }

    let coded: Vec<u8> = LzhufEncoder::compress(&self.rows)?;

    if coded.len() < self.rows.len() {
      Ok((CHUNK_ID_FILE_DESCRIPTORS | CHUNK_ID_COMPRESSED_MASK, Cow::Owned(coded)))
    } else {
      Ok((CHUNK_ID_FILE_DESCRIPTORS, Cow::Borrowed(&self.rows)))
    }
  }
}

#[cfg(test)]
mod tests {
  use std::borrow::Cow;

  use xrf_chunk::{CHUNK_HEADER_SIZE, CHUNK_ID_COMPRESSED_MASK};

  use super::{ArchiveDescriptorTable, DbPayloadLocation, DescriptorName};

  const LOCATION: DbPayloadLocation = DbPayloadLocation {
    size_real: 1,
    size_compressed: 1,
    crc: 1,
    offset: 0,
  };

  fn fill(entries: usize) -> ArchiveDescriptorTable {
    let mut table: ArchiveDescriptorTable = ArchiveDescriptorTable::default();

    table.push_entry(
      &DescriptorName::encode("configs\\").expect("name encodes"),
      &DbPayloadLocation::DIRECTORY,
    );

    for index in 0..entries {
      table.push_entry(
        &DescriptorName::encode(&format!("configs\\entry_{index}.ltx")).expect("name encodes"),
        &LOCATION,
      );
    }

    table
  }

  #[test]
  fn a_row_costs_the_table_exactly_what_its_name_promised() {
    let mut table: ArchiveDescriptorTable = ArchiveDescriptorTable::default();
    let name: DescriptorName = DescriptorName::encode("configs\\system.ltx").expect("name encodes");

    table.push_entry(&name, &LOCATION);

    assert_eq!(table.get_size(), name.get_row_size());
    assert_eq!(name.get_row_size(), "configs\\system.ltx".len() as u64 + 18);
  }

  #[test]
  fn a_row_declares_the_size_the_engine_reads_it_by() {
    let name: DescriptorName = DescriptorName::encode("a").expect("name encodes");
    let mut table: ArchiveDescriptorTable = ArchiveDescriptorTable::default();

    table.push_entry(&name, &LOCATION);

    // `archive_file_header` reads this field as the bytes after it, so its own two are not counted.
    let declared: u16 = u16::from_le_bytes(table.rows[..2].try_into().expect("size field"));

    assert_eq!(u64::from(declared), table.get_size() - 2);
    assert_eq!(
      ArchiveDescriptorTable::ROW_SIZE_MIN,
      name.get_row_size(),
      "and a one-character name is the cheapest row"
    );
  }

  #[test]
  fn a_written_chunk_never_outgrows_the_size_placement_reserved() {
    // The volume size limit relies on this: placement reserves the plain table's size, so no table may take more.
    for entries in [0, 1, 2, 8, 64, 512] {
      let table: ArchiveDescriptorTable = fill(entries);
      let mut written: Vec<u8> = Vec::new();
      let reported: u64 = table.write_to(&mut written).expect("table writes");

      assert_eq!(reported, written.len() as u64, "the report is the bytes written");
      assert!(
        reported <= CHUNK_HEADER_SIZE + table.get_size(),
        "a table of {} row byte(s) wrote {reported}",
        table.get_size()
      );
    }
  }

  #[test]
  fn the_written_form_is_never_the_larger_of_the_two() {
    // The compression mark must match what was written at every size, wherever compression starts to pay.
    for entries in 0..24 {
      let table: ArchiveDescriptorTable = fill(entries);
      let (chunk_id, payload): (u32, Cow<'_, [u8]>) = table.to_chunk().expect("table codes");

      assert_eq!(
        chunk_id & CHUNK_ID_COMPRESSED_MASK != 0,
        (payload.len() as u64) < table.get_size(),
        "the mark says what {entries} entrie(s) were written as"
      );
      assert!(payload.len() as u64 <= table.get_size());
    }
  }

  #[test]
  fn an_empty_table_is_written_plain_rather_than_coded() {
    // LZHUF refuses an empty source, so an empty table is written as a plain chunk 1 without payload.
    let mut written: Vec<u8> = Vec::new();

    ArchiveDescriptorTable::default()
      .write_to(&mut written)
      .expect("table writes");

    assert_eq!(written, [1, 0, 0, 0, 0, 0, 0, 0]);
  }
}
