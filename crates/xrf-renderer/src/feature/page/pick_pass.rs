use crate::feature::page::helper_pick_pass::HelperPickPass;
use crate::feature::scene::statics::gbuffer::static_gbuffer_pass::StaticGBufferPass;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::scene::level::page::helpers::view::helper_draws::HelperDraws;

/// Inputs of a view's pick: the G-buffer and helper passes, the scene's textures and draws, the readback slot, and
/// whether the pick ignores translucent surfaces.
pub(crate) struct PickPass<'a, 'h> {
  pub gbuffer: &'a StaticGBufferPass,
  pub helper_pick: &'a HelperPickPass,
  pub textures: &'a wgpu::BindGroup,
  pub scene: &'h StaticSceneHandles,
  pub helpers: HelperDraws<'a>,
  pub slot: usize,
  pub is_through: bool,
}
