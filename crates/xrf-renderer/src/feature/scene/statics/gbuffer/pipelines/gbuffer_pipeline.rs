use xrf_renderer_core::RenderPipelineDescription;

use crate::feature::scene::statics::draw::static_draw_permutation::StaticDrawPermutation;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_depth_test::GBufferDepthTest;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_layouts::GBufferLayouts;
use crate::scene::static_scene::draw::static_batch::StaticBatch;

/// One of the static scene's G-buffer pipelines: the batch it draws and the fragment entry it draws it by, its
/// permutation (specialised to the batch's class as it is made), its targets and its depth test, none where everything
/// is drawn, hidden or not.
pub(super) struct GBufferPipeline<'a> {
  pub label: &'static str,
  pub batch: StaticBatch,
  pub fragment: &'static str,
  pub permutation: StaticDrawPermutation,
  pub targets: &'a [Option<wgpu::ColorTargetState>],
  pub depth: Option<GBufferDepthTest>,
}

impl GBufferPipeline<'_> {
  /// Its description over what every static draw binds of `layouts`.
  pub(super) fn describe(&self, layouts: GBufferLayouts<'_>) -> RenderPipelineDescription {
    self.describe_in(StaticDrawPermutation::MODULE, layouts)
  }

  /// The same, its entries from `module`, one composing the G-buffer's own with entries of its own.
  pub(super) fn describe_in(&self, module: &'static str, layouts: GBufferLayouts<'_>) -> RenderPipelineDescription {
    let description: RenderPipelineDescription =
      RenderPipelineDescription::new(self.label, module, self.batch.layout.get_vertex_entry())
        .with_fragment(self.fragment)
        .with_permutation(&self.permutation.with_class(self.batch.class))
        .with_bind_group_layouts(&[Some(layouts.view), Some(layouts.texture), Some(layouts.draw)])
        // The packer reversed the winding with the z axis it flipped, so front faces wind counter clockwise.
        .with_primitive(wgpu::PrimitiveState {
          front_face: wgpu::FrontFace::Ccw,
          cull_mode: Some(wgpu::Face::Back),
          ..Default::default()
        })
        .with_targets(self.targets.to_vec());

    match self.depth {
      Some(depth) => description.with_depth_stencil(depth.to_state()),
      None => description,
    }
  }
}
