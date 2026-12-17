use std::io::ErrorKind::UnexpectedEof;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xrf_chunk::{CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_MASK, XrayRead};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, Metadata, format_path};
use xrf_lzhuf::LzhufDecoder;
use xrf_text::XrayEncoding;

use crate::archive_buffer::new_archive_buffer;
use crate::volume::archive_constants::{CHUNK_ID_FILE_DESCRIPTORS_READ, CHUNK_ID_METADATA_READ};
use crate::volume::archive_header::ArchiveHeader;
use crate::volume::metadata::ArchiveMetadata;
use crate::volume::name_table::{ArchiveNameTable, ArchiveNameTableCoding};
use crate::volume::{
  ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveListing, ArchiveVolumeContents,
  ArchiveVolumeFormat,
};
use crate::xrfdb::{XRFDB_MAGIC, XrfdbVolumeReader};

/// Reads what one archive volume holds: a `.db` volume's header chunks here, an `.xrfdb` one's tables through
/// [`XrfdbVolumeReader`].
pub(crate) struct ArchiveReader {
  path: PathBuf,
  file: File,
}

impl ArchiveReader {
  /// Opens a volume.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened.
  pub(crate) fn from_path(path: impl AsRef<Path>) -> XrfResult<Self> {
    let path: &Path = path.as_ref();

    match File::open(path) {
      Ok(file) => Ok(Self {
        file,
        path: path.into(),
      }),
      Err(error) => Err(XrfError::io(
        format!("Failed to read archive file {}, {error}", format_path(path)),
        error.kind(),
      )),
    }
  }

  /// Reads a volume's own tables into its descriptor and its entries. A volume whose extension names neither format is
  /// taken for a `.db` one.
  ///
  /// # Errors
  ///
  /// Returns an error when the volume cannot be read, starts as the other format does, declares sizes its bytes cannot
  /// hold, contains no file descriptors chunk, a second one or a second metadata chunk, or holds a compressed name
  /// table without metadata that neither release's key opens. Malformed volumes are errors, never panics: a corrupt
  /// volume must become a skipped or reported mount rather than aborting the tool.
  pub(crate) fn read_archive(&mut self) -> XrfResult<ArchiveVolumeContents> {
    let metadata: Metadata = self.file.metadata()?;
    let format: ArchiveVolumeFormat = ArchiveVolumeFormat::of_path(&self.path).unwrap_or(ArchiveVolumeFormat::Db);

    self.ensure_format(format)?;

    let ArchiveListing {
      mount_prefix,
      output_root_path,
      entries,
      blocks,
    } = match format {
      ArchiveVolumeFormat::Db => self.read_db(metadata.len())?,
      ArchiveVolumeFormat::Xrfdb => XrfdbVolumeReader::new(&self.path, &self.file, metadata.len()).read()?,
    };

    // Summed here because this is the last point the volume's own entries are known: after the merge a later volume
    // may shadow one of them, and a per-volume total counts what the volume holds rather than what survives.
    let size_compressed: u64 = entries.iter().map(|entry| entry.size_compressed).sum();
    let size_real: u64 = entries.iter().map(|entry| entry.size_real).sum();

    Ok(ArchiveVolumeContents {
      descriptor: ArchiveDescriptor {
        created_at: Self::timestamp_millis(metadata.created().ok()),
        entries: entries.len(),
        format,
        modified_at: Self::timestamp_millis(metadata.modified().ok()),
        output_root_path,
        mount_prefix,
        path: self.path.clone(),
        size_compressed,
        size_real,
      },
      entries,
      blocks,
    })
  }

  /// Refuses a volume that starts as the other format does, and leaves the file at its start.
  fn ensure_format(&mut self, format: ArchiveVolumeFormat) -> XrfResult {
    let mut magic: Vec<u8> = Vec::with_capacity(XRFDB_MAGIC.len());

    (&self.file).take(XRFDB_MAGIC.len() as u64).read_to_end(&mut magic)?;
    self.file.rewind()?;

    match (format, magic == XRFDB_MAGIC) {
      (ArchiveVolumeFormat::Db, true) => Err(XrfError::invalid(format!(
        "archive {} holds an xrfdb volume, and its extension names another format",
        format_path(&self.path)
      ))),
      (ArchiveVolumeFormat::Xrfdb, false) => Err(XrfError::invalid(format!(
        "archive {} is named as an xrfdb volume, and does not start as one",
        format_path(&self.path)
      ))),
      (ArchiveVolumeFormat::Db, false) | (ArchiveVolumeFormat::Xrfdb, true) => Ok(()),
    }
  }

  /// Reads a `.db` volume's header chunks, the file being at its start.
  fn read_db(&mut self, volume_size: u64) -> XrfResult<ArchiveListing> {
    let header: ArchiveHeader = self.read_header(volume_size)?;
    let name_table: ArchiveNameTable = if header.entry_point.is_none() && !self.is_xdb() {
      header.name_table.into_enciphered()
    } else {
      header.name_table
    };
    let entries: Vec<ArchiveFileDescriptor> = name_table.read_entries(&self.path)?;
    let entry_point: Option<&str> = header.entry_point.as_deref();

    Ok(ArchiveListing {
      mount_prefix: ArchiveMetadata::resolve_mount_prefix(entry_point),
      output_root_path: entry_point
        .map(|entry_point| PathBuf::from(ArchiveMetadata::find_root_path(entry_point)))
        .unwrap_or_default(),
      entries,
      blocks: ArchiveBlockTable::default(),
    })
  }

  fn timestamp_millis(timestamp: Option<SystemTime>) -> Option<u64> {
    timestamp?
      .duration_since(UNIX_EPOCH)
      .ok()
      .and_then(|duration| u64::try_from(duration.as_millis()).ok())
  }

  /// Whether this volume is an `.xdb`, whose name table the engine never deciphers.
  fn is_xdb(&self) -> bool {
    self
      .path
      .extension()
      .is_some_and(|extension| extension.to_string_lossy().to_ascii_lowercase().starts_with("xdb"))
  }

  /// Walks the volume's top-level chunks, keeping the name table and the metadata and skipping the rest.
  ///
  /// `CLocatorAPI` reads the first chunk of each id and stops there, so a volume holding two would answer with
  /// whichever one a reader happened to keep: a second of either is refused. The name table is kept as stored until
  /// the walk ends, since whether it is enciphered depends on whether any chunk carried metadata, wherever it stands.
  fn read_header(&mut self, volume_size: u64) -> XrfResult<ArchiveHeader> {
    let mut name_table: Option<ArchiveNameTable> = None;
    let mut entry_point: Option<String> = None;

    loop {
      let raw_chunk_id: u32 = match self.file.read_u32() {
        Ok(data) => data,
        Err(error) if error.kind() == UnexpectedEof => break,
        Err(error) => return Err(error.into()),
      };
      let chunk_size: u32 = self.file.read_u32()?;

      // A chunk's payload lives in this file, so a declared size beyond it is corruption — checked before the size can
      // reach an allocation.
      let position: u64 = self.file.stream_position()?;

      if u64::from(chunk_size) > volume_size.saturating_sub(position) {
        return Err(XrfError::invalid(format!(
          "archive {} declares a {chunk_size}-byte chunk at {position}, beyond its {volume_size}-byte end",
          format_path(&self.path)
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
            format_path(&self.path)
          ))
        })?);
      } else {
        // A volume may carry chunks this reader has no use for; skipping keeps an unknown one from ending the walk.
        self.file.seek(SeekFrom::Current(i64::from(chunk_size)))?;
      }
    }

    Ok(ArchiveHeader {
      entry_point,
      name_table: name_table.ok_or_else(|| {
        XrfError::invalid(format!(
          "archive {} holds no file descriptors chunk",
          format_path(&self.path)
        ))
      })?,
    })
  }

  /// Reads the payload of the chunk the file is positioned at, as stored.
  fn read_stored_chunk(&mut self, size: u32) -> XrfResult<Vec<u8>> {
    let mut buffer: Vec<u8> = new_archive_buffer(size as usize, "an archive header chunk")?;

    self.file.read_exact(buffer.as_mut_slice())?;

    Ok(buffer)
  }

  /// Refuses a chunk of a kind this volume already declared, naming where the second one starts.
  fn second_chunk(&self, kind: &str, position: u64) -> XrfError {
    XrfError::invalid(format!(
      "archive {} holds a second {kind} chunk at {position}, and the engine reads only the first",
      format_path(&self.path)
    ))
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_chunk::{CHUNK_ID_COMPRESSED_MASK, XrayWrite};
  use xrf_lzhuf::LzhufEncoder;
  use xrf_testing::GeneratedResources;

  use super::ArchiveReader;
  use crate::volume::ArchiveVolumeContents;
  use crate::volume::name_table::ArchiveHeaderCipher;

  /// Writes raw bytes as a volume file, since malformed input is a byte-level condition.
  fn volume(name: &str, bytes: &[u8]) -> PathBuf {
    let root: PathBuf = GeneratedResources::path("archive_reader");

    xrf_fs::create_dir_all(&root).expect("scratch root");

    let path: PathBuf = root.join(name);

    xrf_fs::write(&path, bytes).expect("volume written");

    path
  }

  /// A corrupt volume must come back as an error the mount planner can skip and report — with `panic = "abort"` in
  /// release builds, a panic here would take the whole tool down over one bad file.

  #[test]
  fn a_volume_with_no_descriptor_chunk_is_an_error_not_a_panic() {
    let path: PathBuf = volume("empty.db0", b"");

    assert!(
      ArchiveReader::from_path(&path)
        .expect("reader opens")
        .read_archive()
        .is_err()
    );
  }

  #[test]
  fn a_chunk_size_beyond_the_volume_is_an_error_not_an_allocation() {
    // Chunk id 1, declared size u32::MAX: the size must be rejected against the file length before any allocation.
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(1).expect("chunk id");
    bytes.write_u32(u32::MAX).expect("chunk size");

    let path: PathBuf = volume("absurd_size.db0", &bytes);
    let error = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect_err("declared size exceeds the volume");

    assert!(error.to_string().contains("beyond its"), "got: {error}");
  }

  #[test]
  fn an_entry_header_smaller_than_its_prefix_is_an_error_not_an_underflow() {
    // Chunk id 1 holding one descriptor whose header_size (8) is smaller than the fixed 16-byte prefix.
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
    let error = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect_err("header smaller than its prefix");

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
    let error = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect_err("metadata without an entry point");

    assert!(error.to_string().contains("entry_point"), "got: {error}");
  }

  #[test]
  fn a_truncated_descriptor_chunk_is_an_error_not_a_panic() {
    // A descriptor declaring a 20-character name the chunk does not contain.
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

    assert!(
      ArchiveReader::from_path(&path)
        .expect("reader opens")
        .read_archive()
        .is_err()
    );
  }

  #[test]
  fn reads_a_name_table_shadow_of_chornobyl_enciphered() {
    // One entry, compressed and enciphered, in a volume with no metadata: a Russian release's volume.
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
    let contents: ArchiveVolumeContents = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect("the name table deciphers");

    assert_eq!(contents.descriptor.entries, 1);
    assert_eq!(&*contents.entries[0].name, "meshes\\crate.ogf");
  }

  #[test]
  fn a_name_the_engine_buffer_cannot_hold_is_an_error() {
    // A 520-byte name fills the engine's buffer and leaves no room for its terminator.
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
    let error = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect_err("name over the engine's buffer");

    assert!(error.to_string().contains("520-byte buffer"), "got: {error}");
  }

  /// One plain name table chunk holding a single empty entry named `name`.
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
    // `CLocatorAPI::LoadArchive` reads the first table and never sees the second, so which one a volume means is not
    // something a reader may pick.
    let mut bytes: Vec<u8> = Vec::new();

    name_table_chunk(&mut bytes, b"configs\\first.ltx");
    name_table_chunk(&mut bytes, b"configs\\second.ltx");

    let path: PathBuf = volume("two_tables.db0", &bytes);
    let error = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect_err("two name tables");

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
    let error = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect_err("two metadata chunks");

    assert!(error.to_string().contains("second metadata chunk"), "got: {error}");
  }

  #[test]
  fn a_compressed_table_no_key_opens_is_an_error() {
    // The engine deciphers such a table with each release's key and fails the load when neither opens it, so a plain
    // one written without metadata is not a volume the game reads.
    let mut descriptors: Vec<u8> = Vec::new();

    name_table_chunk(&mut descriptors, b"configs\\system.ltx");

    let stored: Vec<u8> = LzhufEncoder::compress(&descriptors[8..]).expect("table compresses");
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(CHUNK_ID_COMPRESSED_MASK | 1).expect("chunk id");
    bytes.write_u32(stored.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&stored);

    let path: PathBuf = volume("plain_compressed.db0", &bytes);
    let error = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect_err("a compressed table neither key opens");

    assert!(error.to_string().contains("neither"), "got: {error}");
  }

  #[test]
  fn an_xdb_volume_reads_a_compressed_table_as_it_stands() {
    let mut descriptors: Vec<u8> = Vec::new();

    name_table_chunk(&mut descriptors, b"configs\\system.ltx");

    let stored: Vec<u8> = LzhufEncoder::compress(&descriptors[8..]).expect("table compresses");
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(CHUNK_ID_COMPRESSED_MASK | 1).expect("chunk id");
    bytes.write_u32(stored.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&stored);

    let path: PathBuf = volume("plain_compressed.xdb0", &bytes);
    let contents: ArchiveVolumeContents = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect("an .xdb table is never enciphered");

    assert_eq!(&*contents.entries[0].name, "configs\\system.ltx");
  }

  #[test]
  fn a_byte_left_after_the_last_row_is_an_error() {
    // `CLocatorAPI::LoadArchive` reads rows until the table is empty, so a lone byte is the start of a row its two-byte
    // size field runs past, and the load fails there.
    let mut bytes: Vec<u8> = Vec::new();

    name_table_chunk(&mut bytes, b"configs\\system.ltx");
    bytes.push(0);

    let size: u32 = u32::from_le_bytes(bytes[4..8].try_into().expect("four bytes")) + 1;

    bytes[4..8].copy_from_slice(&size.to_le_bytes());

    let path: PathBuf = volume("trailing_byte.db0", &bytes);
    let error = ArchiveReader::from_path(&path)
      .expect("reader opens")
      .read_archive()
      .expect_err("a byte past the last row");

    assert!(error.to_string().contains("ends inside a row"), "got: {error}");
  }
}
