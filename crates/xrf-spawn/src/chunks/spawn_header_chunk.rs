use std::path::Path;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use xrf_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{FileImportExport, Ltx, LtxRecordWriter, LtxSectionWrite, LtxWrite, Section};

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnHeaderChunk {
  pub version: u32,
  pub guid: Uuid,
  pub graph_guid: Uuid,
  pub objects_count: u32,
  pub levels_count: u32,
}

impl SpawnHeaderChunk {
  pub const CHUNK_ID: u32 = 0;

  /// The header's file in a game spawn's unpacked folder, which is what tells that folder from a level list's.
  pub const UNPACKED_FILE_NAME: &'static str = "header.ltx";
}

impl ChunkReadWrite for SpawnHeaderChunk {
  /// Read header chunk by position descriptor.
  /// Parses binary data into header chunk representation object.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    log::debug!("Parsing header chunk, {} bytes", reader.read_bytes_remain());

    let header: Self = Self {
      version: reader.read_u32()?,
      guid: Uuid::from_u128(reader.read_u128()?),
      graph_guid: Uuid::from_u128(reader.read_u128()?),
      objects_count: reader.read_u32()?,
      levels_count: reader.read_u32()?,
    };

    reader.assert_read("Expect header chunk to be ended")?;

    Ok(header)
  }

  /// Write header data into chunk writer.
  /// Writes header data in binary format.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.version)?;
    writer.write_u128(self.guid.as_u128())?;
    writer.write_u128(self.graph_guid.as_u128())?;
    writer.write_u32(self.objects_count)?;
    writer.write_u32(self.levels_count)?;

    log::debug!("Written header chunk, {} bytes", writer.bytes_written());

    Ok(())
  }
}

impl FileImportExport for SpawnHeaderChunk {
  /// Import header data from provided path.
  /// Parse ltx files and populate spawn file.
  fn import<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    let ltx: Ltx = Ltx::read_from_path(path.as_ref().join(Self::UNPACKED_FILE_NAME))?;
    let section: &Section = ltx
      .section("header")
      .ok_or_else(|| XrfError::invalid("Spawn header file holds no 'header' section"))?;

    let header: Self = Self {
      version: section.read_field("version")?,
      guid: section.read_field("guid")?,
      graph_guid: section.read_field("graph_guid")?,
      objects_count: section.read_field("objects")?,
      levels_count: section.read_field("level_count")?,
    };

    log::debug!("Imported header chunk");

    Ok(header)
  }

  /// Export header data into provided path.
  /// Creates ltx file config with header chunk description.
  fn export<P: AsRef<Path>>(&self, path: &P) -> XrfResult {
    let mut ltx: LtxRecordWriter = LtxRecordWriter::new();

    ltx
      .with_section("header")
      .set("version", self.version)
      .set("guid", self.guid)
      .set("graph_guid", self.graph_guid)
      .set("objects", self.objects_count)
      .set("level_count", self.levels_count);

    ltx.write_to_path(path.as_ref().join(Self::UNPACKED_FILE_NAME))?;

    log::debug!("Exported header chunk");

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::fs::File;
  use std::io::{Seek, SeekFrom, Write, read_to_string};
  use std::path::{Path, PathBuf};

  use serde_json::to_string_pretty;
  use uuid::{Uuid, uuid};
  use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_ltx::FileImportExport;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::chunks::spawn_header_chunk::SpawnHeaderChunk;

  #[test]
  fn test_read_empty() -> XrfResult {
    // One child of id 0 and size 0: the read must fail rather than answer a default header.
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[0; 8])?.read_child_by_index(0)?;

    let original: XrfResult<SpawnHeaderChunk> = SpawnHeaderChunk::read(&mut reader);

    assert!(original.is_err(), "Expected failure with empty chunk");

    Ok(())
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let filename: String = GeneratedResources::sample_name(file!(), "read_write.chunk");

    let original: SpawnHeaderChunk = SpawnHeaderChunk {
      version: 20,
      guid: Uuid::from_u128(2u128.pow(127)),
      graph_guid: Uuid::from_u128(2u128.pow(64)),
      objects_count: 5050,
      levels_count: 12,
    };

    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 44);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 44);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 52);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(SpawnHeaderChunk::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let original: SpawnHeaderChunk = SpawnHeaderChunk {
      version: 10,
      guid: uuid!("67e55044-10b1-426f-9247-bb680e5fe0c8"),
      graph_guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0d9"),
      objects_count: 550,
      levels_count: 12,
    };

    let export_directory: &Path = &GeneratedResources::sample_root(file!());
    std::fs::create_dir_all(export_directory)?;

    original.export(&export_directory)?;

    assert_eq!(SpawnHeaderChunk::import(&export_directory)?, original);

    Ok(())
  }

  #[test]
  fn refuses_an_unpacked_header_without_its_section() -> XrfResult {
    let directory: PathBuf = GeneratedResources::sample_root(file!()).join("without_header");

    std::fs::create_dir_all(&directory)?;
    std::fs::write(
      directory.join(SpawnHeaderChunk::UNPACKED_FILE_NAME),
      "[other]\nversion = 1\n",
    )?;

    assert!(
      SpawnHeaderChunk::import(&directory).is_err(),
      "a header file holding no header section is refused"
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: SpawnHeaderChunk = SpawnHeaderChunk {
      version: 12,
      guid: uuid!("67e55044-10b1-426f-9247-bb680e5fe0c8"),
      graph_guid: uuid!("67e55023-10b1-426f-9247-bb680e5fe0c8"),
      objects_count: 6432,
      levels_count: 31,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);
    assert_eq!(
      original,
      serde_json::from_str::<SpawnHeaderChunk>(&serialized).map_serialization_err()?
    );

    Ok(())
  }
}
