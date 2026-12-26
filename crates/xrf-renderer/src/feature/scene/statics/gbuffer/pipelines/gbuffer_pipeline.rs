use xrf_renderer_core::RenderPipelineDescription;

use crate::feature::scene::statics::draw::static_draw_permutation::StaticDrawPermutation;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_depth_test::GBufferDepthTest;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_layouts::GBufferLayouts;
use crate::scene::static_scene::draw::static_batch::StaticBatch;

/// Static G-buffer pipeline: its batch and fragment entry, its permutation (specialised to the batch when created), its
/// targets and its depth test, `None` where hidden surfaces are drawn too.
pub(super) struct GBufferPipeline<'a> {
  pub label: &'static str,
  pub batch: StaticBatch,
  pub fragment: &'static str,
  pub permutation: StaticDrawPermutation,
  pub targets: &'a [Option<wgpu::ColorTargetState>],
  pub depth: Option<GBufferDepthTest>,
}

impl GBufferPipeline<'_> {
  /// Returns its description over the static draws' part of `layouts`.
  pub(super) fn describe(&self, layouts: GBufferLayouts<'_>) -> RenderPipelineDescription {
    self.describe_in(StaticDrawPermutation::MODULE, layouts)
  }

  /// Returns the same description with entries from `module`, which composes the G-buffer's module with its own
  /// entries.
  pub(super) fn describe_in(&self, module: &'static str, layouts: GBufferLayouts<'_>) -> RenderPipelineDescription {
    let description: RenderPipelineDescription =
      RenderPipelineDescription::new(self.label, module, self.batch.layout.get_vertex_entry())
        .with_fragment(self.fragment)
        .with_permutation(&self.permutation.with_batch(self.batch))
        .with_bind_group_layouts(&[Some(layouts.view), Some(layouts.texture), Some(layouts.draw)])
        // The packer reversed the winding when it flipped the z axis, so front faces are counter-clockwise.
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
