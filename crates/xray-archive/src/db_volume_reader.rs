use std::io::ErrorKind::UnexpectedEof;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use xray_chunk::{CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_MASK, XrayRead};
use xray_lzhuf::LzhufDecoder;
use xrf_bytes::DeclaredCount;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path};
use xrf_text::XrayEncoding;

use crate::archive_constants::{CHUNK_ID_FILE_DESCRIPTORS_READ, CHUNK_ID_METADATA_READ};
use crate::archive_header::ArchiveHeader;
use crate::db_volume::DbVolume;
use crate::metadata::ArchiveMetadata;
use crate::name_table::{ArchiveNameTable, ArchiveNameTableCoding};

/// Reads the chunks of one volume, `CLocatorAPI::LoadArchive`.
pub(crate) struct DbVolumeReader<'a> {
  path: &'a Path,
  file: File,
}

impl<'a> DbVolumeReader<'a> {
  /// Opens a volume.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened.
  pub(crate) fn open(path: &'a Path) -> XrfResult<Self> {
    let file: File = File::open(path).map_err(|error| {
      XrfError::io(
        format!("Failed to read archive file {}, {error}", format_path(path)),
        error.kind(),
      )
    })?;

    Ok(Self { path, file })
  }

  /// Reads the volume from the start of the file, with the errors of [`DbVolume::read_from_path`].
  pub(crate) fn read(mut self) -> XrfResult<DbVolume> {
    let header: ArchiveHeader = self.read_header()?;
    let name_table: ArchiveNameTable = if header.entry_point.is_none() && !self.is_xdb() {
      header.name_table.into_enciphered()
    } else {
      header.name_table
    };

    Ok(DbVolume {
      entries: name_table.read_entries(self.path)?,
      entry_point: header.entry_point,
    })
  }

  /// Returns whether this is an `.xdb*` volume, whose name table the engine never deciphers.
  fn is_xdb(&self) -> bool {
    self
      .path
      .extension()
      .is_some_and(|extension| extension.to_string_lossy().to_ascii_lowercase().starts_with("xdb"))
  }

  /// Walks the volume's top-level chunks, keeping the name table and the metadata.
  ///
  /// A second chunk of either kind is refused, because `CLocatorAPI` reads only the first. The name table stays
  /// undecoded until the walk ends, since whether it is enciphered depends on whether any chunk holds metadata.
  fn read_header(&mut self) -> XrfResult<ArchiveHeader> {
    let volume_size: u64 = self.file.metadata()?.len();
    let mut name_table: Option<ArchiveNameTable> = None;
    let mut entry_point: Option<String> = None;

    loop {
      let raw_chunk_id: u32 = match self.file.read_u32() {
        Ok(data) => data,
        Err(error) if error.kind() == UnexpectedEof => break,
        Err(error) => return Err(error.into()),
      };
      let chunk_size: u32 = self.file.read_u32()?;

      // Checked against the file's length before the declared size reaches an allocation.
      let position: u64 = self.file.stream_position()?;

      if u64::from(chunk_size) > volume_size.saturating_sub(position) {
        return Err(XrfError::invalid(format!(
          "archive {} declares a {chunk_size}-byte chunk at {position}, beyond its {volume_size}-byte end",
          format_path(self.path)
        )));
      }

      let chunk_id: u32 = raw_chunk_id & CHUNK_ID_MASK;
      let is_compressed: bool = (raw_chunk_id & CHUNK_ID_COMPRESSED_MASK) != 0;

      if CHUNK_ID_FILE_DESCRIPTORS_READ.contains(&chunk_id) {
        if name_table.is_some() {
          return Err(self.second_chunk("file descriptors", position));
        }

        let coding: ArchiveNameTableCoding = if is_compressed {
          ArchiveNameTableCoding::Compressed
        } else {
          ArchiveNameTableCoding::Plain
        };

        name_table = Some(ArchiveNameTable::new(self.read_stored_chunk(chunk_size)?, coding));
      } else if CHUNK_ID_METADATA_READ.contains(&chunk_id) {
        if entry_point.is_some() {
          return Err(self.second_chunk("metadata", position));
        }

        let mut chunk: Vec<u8> = self.read_stored_chunk(chunk_size)?;

        if is_compressed {
          chunk = LzhufDecoder::decompress(&chunk)?;
        }

        let metadata: String = XrayEncoding::WINDOWS_1251.decode_field(&chunk)?;

        entry_point = Some(ArchiveMetadata::find_entry_point(&metadata).ok_or_else(|| {
          XrfError::invalid(format!(
            "archive {} has a metadata chunk without an [header] entry_point",
            format_path(self.path)
          ))
        })?);
      } else {
        // Any other chunk is skipped.
        self.file.seek(SeekFrom::Current(i64::from(chunk_size)))?;
      }
    }

    Ok(ArchiveHeader {
      entry_point,
      name_table: name_table.ok_or_else(|| {
        XrfError::invalid(format!(
          "archive {} holds no file descriptors chunk",
          format_path(self.path)
        ))
      })?,
    })
  }

  /// Reads the stored payload of the chunk at the file's current position.
  fn read_stored_chunk(&mut self, size: u32) -> XrfResult<Vec<u8>> {
    let mut buffer: Vec<u8> = DeclaredCount::new(u64::from(size), "an archive header chunk").allocate_zeroed()?;

    self.file.read_exact(buffer.as_mut_slice())?;

    Ok(buffer)
  }

  /// Returns the error for a repeated chunk, with the position of the second one.
  fn second_chunk(&self, kind: &str, position: u64) -> XrfError {
    XrfError::invalid(format!(
      "archive {} holds a second {kind} chunk at {position}, and the engine reads only the first",
      format_path(self.path)
    ))
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xray_chunk::{CHUNK_ID_COMPRESSED_MASK, XrayWrite};
  use xray_lzhuf::LzhufEncoder;
  use xrf_testing::GeneratedResources;

  use crate::db_volume::DbVolume;
  use crate::name_table::ArchiveHeaderCipher;

  fn volume(name: &str, bytes: &[u8]) -> PathBuf {
    let root: PathBuf = GeneratedResources::path("db_volume_reader");

    xrf_fs::create_dir_all(&root).expect("scratch root");

    let path: PathBuf = root.join(name);

    xrf_fs::write(&path, bytes).expect("volume written");

    path
  }

  /// Release builds use `panic = "abort"`, so a panic here would end the whole tool over one bad file.
  #[test]
  fn a_volume_with_no_descriptor_chunk_is_an_error_not_a_panic() {
    let path: PathBuf = volume("empty.db0", b"");

    assert!(DbVolume::read_from_path(&path).is_err());
  }

  #[test]
  fn a_chunk_size_beyond_the_volume_is_an_error_not_an_allocation() {
    // Chunk id 1 with a declared size of `u32::MAX`, refused before any allocation.
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(1).expect("chunk id");
    bytes.write_u32(u32::MAX).expect("chunk size");

    let path: PathBuf = volume("absurd_size.db0", &bytes);
    let error = DbVolume::read_from_path(&path).expect_err("declared size exceeds the volume");

    assert!(error.to_string().contains("beyond its"), "got: {error}");
  }

  #[test]
  fn an_entry_header_smaller_than_its_prefix_is_an_error_not_an_underflow() {
    // Chunk id 1 with one row whose declared size of 8 is below its fixed 16 bytes.
    let mut descriptors: Vec<u8> = Vec::new();

    descriptors.write_u16(8).expect("header size");
    descriptors.write_u32(0).expect("size real");
    descriptors.write_u32(0).expect("size compressed");
    descriptors.write_u32(0).expect("crc");

    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(1).expect("chunk id");
    bytes.write_u32(descriptors.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&descriptors);

    let path: PathBuf = volume("short_header.db0", &bytes);
    let error = DbVolume::read_from_path(&path).expect_err("header smaller than its prefix");

    assert!(error.to_string().contains("16-byte prefix"), "got: {error}");
  }

  #[test]
  fn a_metadata_chunk_naming_no_entry_point_is_an_error() {
    let metadata: &[u8] = b"[header]\r\nauto_load = true\r\n";
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(666).expect("chunk id");
    bytes.write_u32(metadata.len() as u32).expect("chunk size");
    bytes.extend_from_slice(metadata);
    bytes.write_u32(1).expect("chunk id");
    bytes.write_u32(0).expect("chunk size");

    let path: PathBuf = volume("no_entry_point.db0", &bytes);
    let error = DbVolume::read_from_path(&path).expect_err("metadata without an entry point");

    assert!(error.to_string().contains("entry_point"), "got: {error}");
  }

  #[test]
  fn a_truncated_descriptor_chunk_is_an_error_not_a_panic() {
    // A row declaring a 20-character name the chunk does not contain.
    let mut descriptors: Vec<u8> = Vec::new();

    descriptors.write_u16(36).expect("header size");
    descriptors.write_u32(4).expect("size real");
    descriptors.write_u32(4).expect("size compressed");
    descriptors.write_u32(0).expect("crc");
    descriptors.extend_from_slice(b"tru"); // 3 bytes where 20 were declared.

    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(1).expect("chunk id");
    bytes.write_u32(descriptors.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&descriptors);

    let path: PathBuf = volume("truncated.db0", &bytes);

    assert!(DbVolume::read_from_path(&path).is_err());
  }

  #[test]
  fn reads_a_name_table_shadow_of_chornobyl_enciphered() {
    // A compressed and enciphered table without metadata, as in a volume of the Russian release.
    let name: &[u8] = b"meshes\\crate.ogf";
    let mut descriptors: Vec<u8> = Vec::new();

    descriptors.write_u16(16 + name.len() as u16).expect("header size");
    descriptors.write_u32(4).expect("size real");
    descriptors.write_u32(4).expect("size compressed");
    descriptors.write_u32(7).expect("crc");
    descriptors.extend_from_slice(name);
    descriptors.write_u32(0).expect("offset");

    let stored: Vec<u8> =
      ArchiveHeaderCipher::Russian.encode(&LzhufEncoder::compress(&descriptors).expect("table compresses"));
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(CHUNK_ID_COMPRESSED_MASK | 1).expect("chunk id");
    bytes.write_u32(stored.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&stored);

    let path: PathBuf = volume("enciphered.db0", &bytes);
    let read: DbVolume = DbVolume::read_from_path(&path).expect("the name table deciphers");

    assert_eq!(read.entries.len(), 1);
    assert_eq!(&*read.entries[0].name, "meshes\\crate.ogf");
  }

  #[test]
  fn a_name_the_engine_buffer_cannot_hold_is_an_error() {
    // A 520-byte name fills the engine's buffer without room for its terminator.
    let mut descriptors: Vec<u8> = Vec::new();

    descriptors.write_u16(16 + 520).expect("header size");
    descriptors.write_u32(0).expect("size real");
    descriptors.write_u32(0).expect("size compressed");
    descriptors.write_u32(0).expect("crc");
    descriptors.extend_from_slice(&[b'a'; 520]);
    descriptors.write_u32(0).expect("offset");

    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(1).expect("chunk id");
    bytes.write_u32(descriptors.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&descriptors);

    let path: PathBuf = volume("long_name.db0", &bytes);
    let error = DbVolume::read_from_path(&path).expect_err("name over the engine's buffer");

    assert!(error.to_string().contains("520-byte buffer"), "got: {error}");
  }

  fn name_table_chunk(bytes: &mut Vec<u8>, name: &[u8]) {
    let mut descriptors: Vec<u8> = Vec::new();

    descriptors.write_u16(16 + name.len() as u16).expect("header size");
    descriptors.write_u32(0).expect("size real");
    descriptors.write_u32(0).expect("size compressed");
    descriptors.write_u32(0).expect("crc");
    descriptors.extend_from_slice(name);
    descriptors.write_u32(0).expect("offset");

    bytes.write_u32(1).expect("chunk id");
    bytes.write_u32(descriptors.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&descriptors);
  }

  #[test]
  fn a_second_name_table_is_an_error() {
    // `CLocatorAPI::LoadArchive` reads only the first table, so a second one is refused.
    let mut bytes: Vec<u8> = Vec::new();

    name_table_chunk(&mut bytes, b"configs\\first.ltx");
    name_table_chunk(&mut bytes, b"configs\\second.ltx");

    let path: PathBuf = volume("two_tables.db0", &bytes);
    let error = DbVolume::read_from_path(&path).expect_err("two name tables");

    assert!(
      error.to_string().contains("second file descriptors chunk"),
      "got: {error}"
    );
  }

  #[test]
  fn a_second_metadata_chunk_is_an_error() {
    let mut bytes: Vec<u8> = Vec::new();

    for entry_point in [&b"gamedata"[..], b"$game_data$\\levels"] {
      let metadata: Vec<u8> = [&b"[header]\r\nentry_point = "[..], entry_point, b"\r\n"].concat();

      bytes.write_u32(666).expect("chunk id");
      bytes.write_u32(metadata.len() as u32).expect("chunk size");
      bytes.extend_from_slice(&metadata);
    }

    name_table_chunk(&mut bytes, b"configs\\system.ltx");

    let path: PathBuf = volume("two_headers.db0", &bytes);
    let error = DbVolume::read_from_path(&path).expect_err("two metadata chunks");

    assert!(error.to_string().contains("second metadata chunk"), "got: {error}");
  }

  #[test]
  fn a_compressed_table_no_key_opens_is_an_error() {
    // The engine deciphers a compressed table without metadata and fails when no key opens it, so a plain compressed
    // one is not readable by the game.
    let mut descriptors: Vec<u8> = Vec::new();

    name_table_chunk(&mut descriptors, b"configs\\system.ltx");

    let stored: Vec<u8> = LzhufEncoder::compress(&descriptors[8..]).expect("table compresses");
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(CHUNK_ID_COMPRESSED_MASK | 1).expect("chunk id");
    bytes.write_u32(stored.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&stored);

    let path: PathBuf = volume("plain_compressed.db0", &bytes);
    let error = DbVolume::read_from_path(&path).expect_err("a compressed table neither key opens");

    assert!(error.to_string().contains("neither"), "got: {error}");
  }

  #[test]
  fn an_xdb_reads_a_compressed_table_as_it_stands() {
    let mut descriptors: Vec<u8> = Vec::new();

    name_table_chunk(&mut descriptors, b"configs\\system.ltx");

    let stored: Vec<u8> = LzhufEncoder::compress(&descriptors[8..]).expect("table compresses");
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(CHUNK_ID_COMPRESSED_MASK | 1).expect("chunk id");
    bytes.write_u32(stored.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&stored);

    let path: PathBuf = volume("plain_compressed.xdb0", &bytes);
    let read: DbVolume = DbVolume::read_from_path(&path).expect("an .xdb table is never enciphered");

    assert_eq!(&*read.entries[0].name, "configs\\system.ltx");
  }

  #[test]
  fn a_byte_left_after_the_last_row_is_an_error() {
    // `CLocatorAPI::LoadArchive` reads rows until the table is empty, so a lone byte starts a row that runs past the
    // end.
    let mut bytes: Vec<u8> = Vec::new();

    name_table_chunk(&mut bytes, b"configs\\system.ltx");
    bytes.push(0);

    let size: u32 = u32::from_le_bytes(bytes[4..8].try_into().expect("four bytes")) + 1;

    bytes[4..8].copy_from_slice(&size.to_le_bytes());

    let path: PathBuf = volume("trailing_byte.db0", &bytes);
    let error = DbVolume::read_from_path(&path).expect_err("a byte past the last row");

    assert!(error.to_string().contains("ends inside a row"), "got: {error}");
  }
}
