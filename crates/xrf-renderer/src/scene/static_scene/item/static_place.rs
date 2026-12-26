use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_contract::StaticModelMobility;
use xrf_renderer_core::ShaderStruct;

/// Place of a draw: its matrix, lighting and skinning words.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Place")]
pub(crate) struct StaticPlace {
  pub transform: Mat4,
  /// Hemisphere scale and bias, index of its impostor or `-1`, and the matrix's largest axis scale.
  pub info: Vec4,
  /// Hemisphere cube of a spawned object, with its six faces (`+x +y +z -x -y -z`) as bytes in `x` and `y`; `w` is one
  /// when it has a cube.
  pub cube: UVec4,
  /// Skinning words: first bone matrix row, first link vertex, first model arena vertex, and bone count, zero when
  /// rigid.
  ///
  /// Last frame's matrices follow this frame's. A movable place sets [`StaticPlace::MOVABLE`] in `w` and stores last
  /// frame's transform as three rows after the matrices, or at the first row when rigid.
  pub skin: UVec4,
}

impl StaticPlace {
  /// Bit in skin `w` of a movable place, first-person ones included, whose motion comes from last frame's transform.
  pub(crate) const MOVABLE: u32 = 1 << 31;
  /// Bit in skin `w` of a first-person place, whose transform is in the eye's space and which draws through the
  /// camera's first-person lens.
  pub(crate) const FIRST_PERSON: u32 = 1 << 30;
  /// Skin `w` bits holding the bone count.
  pub(crate) const BONES: u32 = !(Self::MOVABLE | Self::FIRST_PERSON);

  /// Returns the skin `w` bits for an object's mobility.
  pub(crate) const fn get_mobility_flags(mobility: StaticModelMobility) -> u32 {
    match mobility {
      StaticModelMobility::Static => 0,
      StaticModelMobility::Movable => Self::MOVABLE,
      StaticModelMobility::FirstPerson => Self::MOVABLE | Self::FIRST_PERSON,
    }
  }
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
