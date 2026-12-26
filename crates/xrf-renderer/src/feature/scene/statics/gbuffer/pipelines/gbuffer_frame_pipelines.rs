use xrf_error::XrfResult;

use crate::feature::scene::statics::draw::static_draw_permutation::StaticDrawPermutation;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_depth_test::GBufferDepthTest;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_layouts::GBufferLayouts;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_pipeline::GBufferPipeline;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;

/// Pipelines of a frame's G-buffer draws, each list with one a batch in `StaticBatch::list_deferred` order.
pub(in crate::feature::scene::statics::gbuffer) struct GBufferFramePipelines {
  /// Depth-only draw of each batch before its shading. An opaque batch's is used only where the frame asks for a depth
  /// pass.
  pub prepasses: Vec<wgpu::RenderPipeline>,
  /// Shading of each batch: a cut-out one where its depth-only draw left its depth, an opaque one with its own depth
  /// test.
  pub draws: Vec<wgpu::RenderPipeline>,
  /// Same draws, with the opaque batches shaded where the depth pass left their depth.
  pub prepassed_draws: Vec<wgpu::RenderPipeline>,
}

impl GBufferFramePipelines {
  /// Creates a frame's draws with the code `permutation` keeps.
  pub(super) fn create(
    source: PipelineSource<'_>,
    layouts: GBufferLayouts<'_>,
    permutation: StaticDrawPermutation,
  ) -> XrfResult<Self> {
    let targets: [Option<wgpu::ColorTargetState>; 5] = ViewTargets::get_marching_gbuffer_targets();
    // The depth-only draw writes none of the G-buffer's targets.
    let untouched: Vec<Option<wgpu::ColorTargetState>> = targets
      .iter()
      .flatten()
      .map(|target| {
        Some(wgpu::ColorTargetState {
          write_mask: wgpu::ColorWrites::empty(),
          ..target.clone()
        })
      })
      .collect();
    let shade = |batch: StaticBatch, opaque: GBufferDepthTest| -> XrfResult<wgpu::RenderPipeline> {
      let (fragment, depth): (&'static str, GBufferDepthTest) = match batch.class {
        StaticClass::CutOut => ("fs_cut_out", GBufferDepthTest::KEPT),
        _ => ("fs_opaque", opaque),
      };

      source.get_render_pipeline(
        &GBufferPipeline {
          label: "static g-buffer",
          batch,
          fragment,
          permutation,
          targets: &targets,
          depth: Some(depth),
        }
        .describe(layouts),
      )
    };

    Ok(Self {
      prepasses: StaticBatch::list_deferred()
        .map(|batch| {
          source.get_render_pipeline(
            &GBufferPipeline {
              label: "static g-buffer depth",
              batch,
              fragment: match batch.class {
                StaticClass::CutOut => "fs_depth_cut_out",
                _ => "fs_depth_opaque",
              },
              permutation,
              targets: &untouched,
              depth: Some(GBufferDepthTest::NEAREST),
            }
            .describe(layouts),
          )
        })
        .collect::<XrfResult<_>>()?,
      draws: StaticBatch::list_deferred()
        .map(|batch| shade(batch, GBufferDepthTest::NEAREST))
        .collect::<XrfResult<_>>()?,
      prepassed_draws: StaticBatch::list_deferred()
        .map(|batch| shade(batch, GBufferDepthTest::KEPT))
        .collect::<XrfResult<_>>()?,
    })
  }
}
