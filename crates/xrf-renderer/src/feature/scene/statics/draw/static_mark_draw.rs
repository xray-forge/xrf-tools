use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::pass::view::view_binding::ViewBinding;

/// Inputs of the pass that marks the spawned models with helpers: the view's camera, the scene's draws and textures,
/// the marked models' places and colours (`HelpersFeature::get_marks`), and the argument buffers of the visible
/// clusters.
pub(crate) struct StaticMarkDraw<'a> {
  pub view: &'a ViewBinding,
  pub draws: &'a StaticDraws,
  pub textures: &'a wgpu::BindGroup,
  pub marks: &'a wgpu::BindGroup,
  pub args: &'a [&'a wgpu::Buffer],
}
