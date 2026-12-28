use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::XrfResult;

use crate::level::shaders::level_shader_entry::LevelShaderEntry;
use crate::level::shaders::level_shader_reference::LevelShaderReference;

/// Shader table of a level, the `fsL_SHADERS` chunk: every shader and texture set its geometry references.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelShadersChunk {
  pub entries: Vec<LevelShaderEntry>,
}

impl LevelShadersChunk {
  pub const CHUNK_ID: u32 = 2;

  /// Bytes of the smallest entry, the terminator of an empty string.
  pub const MIN_ENTRY_SIZE: u64 = 1;

  /// Iterates the entries the renderer resolves.
  pub fn references(&self) -> impl Iterator<Item = &LevelShaderReference> {
    self.entries.iter().filter_map(|entry| match entry {
      LevelShaderEntry::Reference(reference) => Some(reference),
      _ => None,
    })
  }

  /// Iterates the entries that crash the renderer.
  pub fn malformed(&self) -> impl Iterator<Item = &str> {
    self.entries.iter().filter_map(|entry| match entry {
      LevelShaderEntry::Malformed(raw) => Some(raw.as_str()),
      _ => None,
    })
  }
}

impl ChunkReadWrite for LevelShadersChunk {
  /// Reads the shader table.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let count: u32 = reader.read_u32()?;
    let mut entries: Vec<LevelShaderEntry> =
      reader.reserve_declared(count.into(), Self::MIN_ENTRY_SIZE, "level shaders")?;

    for _ in 0..count {
      entries.push(LevelShaderEntry::parse(&reader.read_w1251_string()?));
    }

    reader.ensure_read("Expect level shaders chunk to be ended")?;

    Ok(Self { entries })
  }

  /// Writes the shader table.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(u32::narrow(self.entries.len(), "level shaders")?)?;

    for entry in &self.entries {
      writer.write_w1251_string(&entry.to_raw())?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::level::shaders::level_shader_entry::LevelShaderEntry;
  use crate::level::shaders::level_shader_reference::LevelShaderReference;
  use crate::level::shaders::level_shaders_chunk::LevelShadersChunk;

  #[test]
  fn splits_entries_by_resolvability() {
    let chunk: LevelShadersChunk = LevelShadersChunk {
      entries: vec![
        LevelShaderEntry::Empty,
        LevelShaderEntry::Malformed(String::from("broken")),
        LevelShaderEntry::parse("shader/texture"),
      ],
    };

    assert_eq!(chunk.references().count(), 1);
    assert_eq!(chunk.malformed().collect::<Vec<_>>(), vec!["broken"]);
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let filename: String = String::from("read_write.chunk");
    let mut writer: ChunkWriter = ChunkWriter::new();

    let original: LevelShadersChunk = LevelShadersChunk {
      entries: vec![
        LevelShaderEntry::Empty,
        LevelShaderEntry::Malformed(String::from("no_delimiter")),
        LevelShaderEntry::Reference(LevelShaderReference {
          shader: String::from("def_shaders\\def_vertex"),
          textures: vec![String::from("prop\\prop_fence")],
        }),
      ],
    };

    original.write(&mut writer)?;

    writer.flush_chunk_into(
      &mut GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?,
      LevelShadersChunk::CHUNK_ID,
    )?;

    let file: FileSlice = GeneratedResources::open_slice(&GeneratedResources::sample_name(file!(), &filename))?;

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(LevelShadersChunk::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn rejects_entry_count_larger_than_the_chunk_before_reserving_it() -> XrfResult {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[255, 255, 255, 255])?;

    let error: String = LevelShadersChunk::read(&mut reader)
      .expect_err("expect the declared entry count to exceed the chunk")
      .to_string();

    assert!(
      error.contains("level shaders declares 4294967295 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }
}
