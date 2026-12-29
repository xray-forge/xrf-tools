use crate::feature::scene::statics::gbuffer::static_gbuffer_pass::StaticGBufferPass;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Inputs of the helper marks pass: the G-buffer pass whose pipelines redraw the marked models, the view's camera and
/// textures, the scene's draws and the view's depth.
pub(crate) struct HelperMarksPass<'a, 'h> {
  pub gbuffer: &'a StaticGBufferPass,
  pub view: &'a ViewBinding,
  pub textures: &'a wgpu::BindGroup,
  pub scene: &'h StaticSceneHandles,
  pub handles: ViewTargetHandles,
}
