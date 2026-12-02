use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

/// Where something stands: its matrix, then what lights it.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Place")]
pub(crate) struct StaticPlace {
  pub transform: Mat4,
  /// The hemisphere's scale and bias, the impostor it stands for or `-1`, and the matrix's largest axis scale.
  pub info: Vec4,
  /// A spawned object's hemisphere cube, its six faces (`+x +y +z -x -y -z`) as bytes in `x` and `y`; `w` one where it
  /// has one.
  pub cube: UVec4,
  /// A skinned model's: its bone matrices' first row, its links' first vertex, its own first vertex in the model arena,
  /// and how many bones it has, zero where it is rigid. The last frame's matrices follow this frame's. A movable
  /// object's `w` carries [`StaticPlace::MOVABLE`] over its bones, and its last frame's transform follows its matrices
  /// as three rows more (a rigid one's first row is that transform's).
  pub skin: UVec4,
}

impl StaticPlace {
  /// The skin's `w` bit of a movable place, whose last frame's transform its motion is read from.
  pub(crate) const MOVABLE: u32 = 1 << 31;
  /// The skin's `w` bits counting its bones.
  pub(crate) const BONES: u32 = !Self::MOVABLE;
}

impl Default for StaticPlace {
  fn default() -> Self {
    Self {
      transform: Mat4::IDENTITY,
      info: Vec4::new(1.0, 0.0, -1.0, 1.0),
      cube: UVec4::ZERO,
      skin: UVec4::ZERO,
    }
  }
}
