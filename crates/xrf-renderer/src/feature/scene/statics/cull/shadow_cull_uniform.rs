use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

/// The most views one shadow cull takes: a copy of the visible list each, as many as one storage binding holds.
pub(crate) const SHADOW_CULL_VIEWS: usize = StaticCullScratch::MOST_LIST_COPIES as usize;

/// What a cull of several shadow views in one dispatch is told of each view (`cs_cull_shadow_*`): its frustum, where its
/// range of the shared visible list and draw arguments starts, and what it keeps.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ShadowCull")]
pub(crate) struct ShadowCullUniform {
  /// Each view's frustum, six planes pointing inward a view, as `CameraUniform::planes` holds them.
  pub planes: [Vec4; 6 * SHADOW_CULL_VIEWS],
  /// Each view's first entry of the visible list and first word of the draw arguments, and its flags (`ShadowCull`'s
  /// constants), as `x`, `y` and `z`.
  pub ranges: [UVec4; SHADOW_CULL_VIEWS],
  /// How many views there are, as `x`.
  pub count: UVec4,
}
