use xrf_renderer_contract::VertexLayout;

use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::pass::view::view_binding::ViewBinding;

/// Bind groups below the group of the pass, for every water batch: the view, the bindless textures, and the draw
/// parameters of each vertex layout.
#[derive(Clone, Copy)]
pub(crate) struct WaterGroups<'a> {
  pub view: &'a ViewBinding,
  pub textures: &'a wgpu::BindGroup,
  pub layouts: [StaticDrawParameters; VertexLayout::COUNT],
}
