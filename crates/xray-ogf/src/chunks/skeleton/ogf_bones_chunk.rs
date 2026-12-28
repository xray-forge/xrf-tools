use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::XrfResult;

use crate::data::skeleton::ogf_bone::OgfBone;

#[derive(Debug)]
pub struct OgfBonesChunk {
  pub bones: Vec<OgfBone>,
}

impl OgfBonesChunk {
  pub const CHUNK_ID: u32 = 13;
}

impl ChunkReadWrite for OgfBonesChunk {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let count: u32 = reader.read_u32()?;
    let mut bones: Vec<OgfBone> = reader.reserve_declared(count.into(), OgfBone::MIN_SERIALIZED_SIZE, "ogf bones")?;

    for _ in 0..count {
      bones.push(reader.read_xr()?);
    }

    reader.ensure_read("Expect all data to be read from ogf bones chunk")?;

    Ok(Self { bones })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(u32::narrow(self.bones.len(), "ogf bones")?)?;

    for bone in &self.bones {
      writer.write_xr(bone)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReadWrite, ChunkReader, InMemoryChunkDataSource};
  use xrf_error::XrfResult;

  use crate::chunks::skeleton::ogf_bones_chunk::OgfBonesChunk;

  #[test]
  fn rejects_bone_count_larger_than_the_chunk_before_reserving_it() -> XrfResult {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[255, 255, 255, 255])?;

    let error: String = OgfBonesChunk::read(&mut reader)
      .expect_err("expect the declared bone count to exceed the chunk")
      .to_string();

    assert!(
      error.contains("ogf bones declares 4294967295 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }
}
