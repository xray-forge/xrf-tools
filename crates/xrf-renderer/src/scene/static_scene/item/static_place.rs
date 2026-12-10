use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;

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
  /// Skinning words: first bone matrix row, first link vertex, first model arena vertex, and bone count (zero when
  /// rigid). Last frame's matrices follow this frame's. Movable places set [`StaticPlace::MOVABLE`] in `w` and store
  /// last frame's transform as three more rows after the matrices (a rigid one's first row).
  pub skin: UVec4,
}

impl StaticPlace {
  /// Skin `w` bit of a movable place, whose motion is read from last frame's transform; a first-person place sets it
  /// too.
  pub(crate) const MOVABLE: u32 = 1 << 31;
  /// Skin `w` bit of a first-person place, whose transform is from the eye's space and which draws through the
  /// camera's first-person lens.
  pub(crate) const FIRST_PERSON: u32 = 1 << 30;
  /// Skin `w` bits holding the bone count.
  pub(crate) const BONES: u32 = !(Self::MOVABLE | Self::FIRST_PERSON);

  /// The skin `w` bits a spawned object's place sets by how it moves.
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
