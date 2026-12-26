use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

/// Most views in one shadow cull, each with its own copy of the visible list within one storage binding.
pub(crate) const SHADOW_CULL_VIEWS: usize = StaticCullScratch::MOST_LIST_COPIES as usize;

/// Views of one shadow cull dispatch (`cs_cull_shadow_*`): each one's frustum, its start in the shared visible list and
/// draw arguments, and its flags.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ShadowCull")]
pub(crate) struct ShadowCullUniform {
  /// Six inward frustum planes a view, as in `CameraUniform::planes`.
  pub planes: [Vec4; 6 * SHADOW_CULL_VIEWS],
  /// First entry of the visible list, first word of the draw arguments and flags (`ShadowCull`'s constants) of each
  /// view, as `x`, `y` and `z`.
  pub ranges: [UVec4; SHADOW_CULL_VIEWS],
  /// Number of views, as `x`.
  pub count: UVec4,
}
