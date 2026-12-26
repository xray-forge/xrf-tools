use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::pass::view::view_binding::ViewBinding;

/// Bindings of the G-buffer's static draws beside their arguments: the view, the static scene's draws, and the texture
/// cache's group.
#[derive(Clone, Copy)]
pub(crate) struct StaticDrawBindings<'a> {
  pub view: &'a ViewBinding,
  pub draws: &'a StaticDraws,
  pub textures: &'a wgpu::BindGroup,
}

impl<'a> StaticDrawBindings<'a> {
  pub(crate) fn new(view: &'a ViewBinding, draws: &'a StaticDraws, textures: &'a wgpu::BindGroup) -> Self {
    Self { view, draws, textures }
  }
}
