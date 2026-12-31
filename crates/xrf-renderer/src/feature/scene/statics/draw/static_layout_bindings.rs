use xrf_renderer_contract::VertexLayout;

use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::pass::view::view_binding::ViewBinding;

/// Bindings of a pass drawing the static scene's surfaces beside its own: the view, each vertex layout's draw
/// parameters, and the texture cache's group.
#[derive(Clone, Copy)]
pub(crate) struct StaticLayoutBindings<'a> {
  pub view: &'a ViewBinding,
  pub layouts: &'a [StaticDrawParameters; VertexLayout::COUNT],
  pub textures: &'a wgpu::BindGroup,
}

impl<'a> StaticLayoutBindings<'a> {
  pub(crate) fn new(
    view: &'a ViewBinding,
    layouts: &'a [StaticDrawParameters; VertexLayout::COUNT],
    textures: &'a wgpu::BindGroup,
  ) -> Self {
    Self {
      view,
      layouts,
      textures,
    }
  }
}
