use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::XrfResult;

/// Bone part of a skeleton, `SBonePart` in `EOBJ_CHUNK_BONEPARTS2`: a named group of bones a motion can play on alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableBonePart {
  pub alias: String,
  /// Names of the bones.
  pub bones: Vec<String>,
}

impl EditableBonePart {
  /// Size of a part with an empty alias and no bones.
  pub const MIN_SERIALIZED_SIZE: u64 = 1 + 4;
}

impl ChunkReadWrite for EditableBonePart {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let alias: String = reader.read_w1251_string()?;
    let count: u32 = reader.read_u32()?;
    let mut bones: Vec<String> = reader.reserve_declared(count.into(), 1, "bone part bones")?;

    for _ in 0..count {
      bones.push(reader.read_w1251_string()?);
    }

    Ok(Self { alias, bones })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.alias)?;
    writer.write_u32(u32::narrow(self.bones.len(), "Bone part bones")?)?;

    for bone in &self.bones {
      writer.write_w1251_string(bone)?;
    }

    Ok(())
  }
}
