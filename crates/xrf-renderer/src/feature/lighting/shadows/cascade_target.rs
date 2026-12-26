use xrf_renderer_core::GraphTexture;

use crate::pass::view::view_binding::ViewBinding;

/// Target of a cascade's casters: the pass's name in the timings, the maps and their layer, and the cascade's view.
#[derive(Clone, Copy)]
pub(crate) struct CascadeTarget<'a> {
  pub name: &'static str,
  pub maps: GraphTexture,
  pub layer: u32,
  /// Whether the layer's contents are kept or cleared before the draw.
  pub load: wgpu::LoadOp<f32>,
  pub view: &'a ViewBinding,
}
