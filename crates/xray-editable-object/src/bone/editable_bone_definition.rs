use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

/// Place of a bone in its skeleton, the first `BONE_CHUNK_DEF` of the bone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableBoneDefinition {
  pub name: String,
  /// Name of the parent bone, empty for the root.
  pub parent: String,
  /// Name of the weight map in the meshes this bone moves.
  pub weight_map: String,
}

impl ChunkReadWrite for EditableBoneDefinition {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      name: reader.read_w1251_string()?,
      parent: reader.read_w1251_string()?,
      weight_map: reader.read_w1251_string()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.name)?;
    writer.write_w1251_string(&self.parent)?;
    writer.write_w1251_string(&self.weight_map)?;

    Ok(())
  }
}
