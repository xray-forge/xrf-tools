use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldWriter};
use xrf_error::XrfResult;

use crate::vector_3d::Vector3d;

/// Sphere, the engine's `Fsphere`: centre `P` and radius `R`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sphere {
  pub center: Vector3d,
  pub radius: f32,
}

impl Sphere {
  /// Size of a centre and a radius, four `f32`s.
  pub const SERIALIZED_SIZE: u64 = 16;
}

/// Stored as the centre, then the radius: the raw bytes of an `Fsphere`, or the vector and float fields that
/// `CSE_Shape::cform_write` gives an ini stream.
impl ChunkFieldReadWrite for Sphere {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      center: reader.read_xr()?,
      radius: reader.read_f32()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_xr(&self.center)?;
    writer.write_f32(self.radius)
  }
}
