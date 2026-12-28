use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;
use xrf_math::Vector3d;

/// Placement of a dynamic object in the Actor Editor's preview, `EOBJ_CHUNK_ACTORTRANSFORM`. The rotation is in
/// radians, in the component order of the editor's vector.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableActorTransform {
  pub position: Vector3d,
  pub rotation: Vector3d,
}

impl ChunkReadWrite for EditableActorTransform {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      position: reader.read_xr()?,
      rotation: reader.read_xr()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    self.position.write(writer)?;
    self.rotation.write(writer)?;

    Ok(())
  }
}
