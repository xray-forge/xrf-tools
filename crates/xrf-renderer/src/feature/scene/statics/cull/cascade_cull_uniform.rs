use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::contract::feature::lighting::render_shadow_settings::RENDER_MAX_SHADOW_CASCADES;

/// The most cuts one cull of the sun cascades takes: each cascade's, and each one's band of a static layer drawn ahead.
pub(crate) const CASCADE_CULL_CUTS: usize = 2 * RENDER_MAX_SHADOW_CASCADES;

/// What a cull of every sun cascade's cut in one dispatch is told of each cut (`cs_cull_cascade_*`): its frustum, where
/// its range of the shared visible list and draw arguments starts, and whether it keeps only the trees whose shadows
/// reach the camera.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "CascadeCull")]
pub(crate) struct CascadeCullUniform {
  /// Each cut's frustum, six planes pointing inward a cut, as `CameraUniform::planes` holds them.
  pub planes: [Vec4; 6 * CASCADE_CULL_CUTS],
  /// Each cut's first entry of the visible list and first word of the draw arguments, and whether it keeps only the
  /// trees whose shadows reach the camera (`StaticCullUniform::receivers`), as `x`, `y` and `z`.
  pub cuts: [UVec4; CASCADE_CULL_CUTS],
  /// How many cuts there are, as `x`.
  pub count: UVec4,
}
