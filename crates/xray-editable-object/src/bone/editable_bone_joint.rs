use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xray_skeleton::{SkeletonJointKind, SkeletonJointLimit};
use xrf_error::XrfResult;

/// Joint of a bone, `BONE_CHUNK_IK_JOINT`. The break limits and friction of `SJointIKData` have chunks of their own.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableBoneJoint {
  pub kind: SkeletonJointKind,
  /// Limits per axis as authored: XYZ for a joint, Z-wheel and X-steer for a wheel. An OGF stores each limit negated
  /// and swapped.
  pub limits: [SkeletonJointLimit; 3],
  pub spring_factor: f32,
  pub damping_factor: f32,
}

impl ChunkReadWrite for EditableBoneJoint {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      kind: SkeletonJointKind::from(reader.read_u32()?),
      limits: [reader.read_xr()?, reader.read_xr()?, reader.read_xr()?],
      spring_factor: reader.read_f32()?,
      damping_factor: reader.read_f32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(u32::from(self.kind))?;

    for limit in &self.limits {
      limit.write(writer)?;
    }

    writer.write_f32(self.spring_factor)?;
    writer.write_f32(self.damping_factor)?;

    Ok(())
  }
}
