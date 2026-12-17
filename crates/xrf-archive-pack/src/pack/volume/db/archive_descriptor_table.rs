use std::borrow::Cow;
use std::io::Write;

use xrf_archive::{
  CHUNK_HEADER_SIZE, CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_FILE_DESCRIPTORS, DESCRIPTOR_ROW_FIELDS_SIZE,
  DESCRIPTOR_ROW_SIZE_FIELD_SIZE,
};
use xrf_chunk::FormatWidth;
use xrf_error::XrfResult;
use xrf_lzhuf::LzhufEncoder;

use crate::pack::volume::db::{DbPayloadLocation, DescriptorName};

/// Archive descriptor rows encoded as chunk 1.
#[derive(Clone)]
pub(crate) struct ArchiveDescriptorTable {
  rows: Vec<u8>,
}

impl ArchiveDescriptorTable {
  /// Cheapest row an entry can cost: the leading size field, the numeric fields, and a one-character name.
  pub(crate) const ROW_SIZE_MIN: u64 = DESCRIPTOR_ROW_SIZE_FIELD_SIZE as u64 + DESCRIPTOR_ROW_FIELDS_SIZE as u64 + 1;

  /// Seed a table with the zero-payload rows that let any single volume list the whole tree.
  pub(crate) fn of_directories(directories: &[String]) -> XrfResult<Self> {
    let mut table: Self = Self { rows: Vec::new() };

    for directory in directories {
      // `CLocatorAPI` recognizes archive directories by this delimiter, not by their zero payload.
      table.push_entry(
        &DescriptorName::encode(&format!("{directory}\\"))?,
        &DbPayloadLocation {
          size_real: 0,
          size_compressed: 0,
          crc: 0,
          offset: 0,
        },
      );
    }

    Ok(table)
  }

  /// Append one row, whether it names a directory or a file.
  pub(crate) fn push_entry(&mut self, name: &DescriptorName, location: &DbPayloadLocation) {
    self.rows.extend_from_slice(&name.declared_size.to_le_bytes());
    self.rows.extend_from_slice(&location.size_real.to_le_bytes());
    self.rows.extend_from_slice(&location.size_compressed.to_le_bytes());
    self.rows.extend_from_slice(&location.crc.to_le_bytes());
    self.rows.extend_from_slice(&name.encoded);
    self.rows.extend_from_slice(&location.offset.to_le_bytes());
  }

  /// Bytes the plain table occupies, which is what a volume reserves for its descriptor chunk.
  pub(crate) fn get_size(&self) -> u64 {
    self.rows.len() as u64
  }

  /// Write the table as chunk 1 and report the bytes it took.
  pub(crate) fn write_to(&self, writer: &mut impl Write) -> XrfResult<u64> {
    let (chunk_id, payload): (u32, Cow<'_, [u8]>) = self.to_chunk()?;

    Self::write_chunk(writer, chunk_id, &payload)
  }

  /// Write the table as chunk 1 uncompressed, as a volume without metadata needs it: `CLocatorAPI::LoadArchive` takes a
  /// compressed table there for an enciphered one and cannot read it.
  pub(crate) fn write_plain_to(&self, writer: &mut impl Write) -> XrfResult<u64> {
    Self::write_chunk(writer, CHUNK_ID_FILE_DESCRIPTORS, &self.rows)
  }

  fn write_chunk(writer: &mut impl Write, chunk_id: u32, payload: &[u8]) -> XrfResult<u64> {
    writer.write_all(&chunk_id.to_le_bytes())?;
    writer.write_all(&u32::narrow(payload.len(), "archive descriptor chunk")?.to_le_bytes())?;
    writer.write_all(payload)?;

    Ok(CHUNK_HEADER_SIZE + payload.len() as u64)
  }

  /// Returns chunk 1 with LZHUF compression only when it shrinks the table.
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

  use xrf_archive::{CHUNK_HEADER_SIZE, CHUNK_ID_COMPRESSED_MASK};

  use super::{ArchiveDescriptorTable, DbPayloadLocation, DescriptorName};

  const LOCATION: DbPayloadLocation = DbPayloadLocation {
    size_real: 1,
    size_compressed: 1,
    crc: 1,
    offset: 0,
  };

  fn table_of(directories: &[&str]) -> ArchiveDescriptorTable {
    ArchiveDescriptorTable::of_directories(&directories.iter().map(|name| String::from(*name)).collect::<Vec<_>>())
      .expect("directories encode")
  }

  fn fill(directories: &[&str], entries: usize) -> ArchiveDescriptorTable {
    let mut table: ArchiveDescriptorTable = table_of(directories);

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
    let mut table: ArchiveDescriptorTable = table_of(&[]);
    let name: DescriptorName = DescriptorName::encode("configs\\system.ltx").expect("name encodes");

    table.push_entry(&name, &LOCATION);

    assert_eq!(table.get_size(), name.get_row_size());
    assert_eq!(name.get_row_size(), "configs\\system.ltx".len() as u64 + 18);
  }

  #[test]
  fn a_row_declares_the_size_the_engine_reads_it_by() {
    let name: DescriptorName = DescriptorName::encode("a").expect("name encodes");
    let mut table: ArchiveDescriptorTable = table_of(&[]);

    table.push_entry(&name, &LOCATION);

    // `archive_file_header` reads this field as the bytes following it, so it must exclude its own two.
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
    // The whole cap guarantee rests on this: placement budgets `size()` for a chunk whose coded length it cannot yet
    // know, so no table may write more than that plus its chunk header.
    for entries in [0, 1, 2, 8, 64, 512] {
      let table: ArchiveDescriptorTable = fill(&["configs"], entries);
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
    // Whichever way the table happens to code at a given size, the mark must describe what was written and the
    // payload must not exceed the plain table. Sizes are swept rather than picked, because where coding starts to
    // pay is a property of the coder and not something this rule may depend on.
    for entries in 0..24 {
      let table: ArchiveDescriptorTable = fill(&["configs"], entries);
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
    // LZHUF refuses an empty source, so asking it would fail rather than fall back. Chunk 1 with a zero payload is
    // what a reader walks past.
    let mut written: Vec<u8> = Vec::new();

    table_of(&[]).write_to(&mut written).expect("table writes");

    assert_eq!(written, [1, 0, 0, 0, 0, 0, 0, 0]);
  }
}
