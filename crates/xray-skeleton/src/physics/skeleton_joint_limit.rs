use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// Limits of one joint axis in radians, with its spring and damping, `SJointLimit`.
///
/// An editable object stores the range as authored; an OGF stores each limit negated and the two swapped
/// (`SJointIKData::Export`).
#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonJointLimit {
  pub min: f32,
  pub max: f32,
  pub spring_factor: f32,
  pub damping_factor: f32,
}

impl SkeletonJointLimit {
  /// Size of four `f32`s.
  pub const SERIALIZED_SIZE: u64 = 16;
}

impl ChunkReadWrite for SkeletonJointLimit {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      min: reader.read_f32()?,
      max: reader.read_f32()?,
      spring_factor: reader.read_f32()?,
      damping_factor: reader.read_f32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_f32(self.min)?;
    writer.write_f32(self.max)?;
    writer.write_f32(self.spring_factor)?;
    writer.write_f32(self.damping_factor)?;

    Ok(())
  }
}
