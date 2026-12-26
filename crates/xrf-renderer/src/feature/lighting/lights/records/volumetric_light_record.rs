use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

/// Shafts of one shadowed light, in view space, as the volumetric light pass draws them (`accum_volumetric`).
///
/// The slices cross the box about the light's sphere, facing the camera and stepping away from it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "VolumetricLight")]
pub(crate) struct VolumetricLightRecord {
  /// Corner of the box nearest the camera, then the count of slices.
  pub near: Vec4,
  /// Far corner, its depth stretched as the slices thin (`vMaxBounds`), then the index of the light's record.
  pub far: Vec4,
  /// Colour scaled by the shafts' intensity, then `1 / att_R²`.
  pub color: Vec4,
  /// Reach of a spot's frustum along its axis, scaled by the distance; the projector's slot; one for a spot, whose
  /// frustum clips the slices, else zero; and an unused value.
  pub frustum: Vec4,
}
