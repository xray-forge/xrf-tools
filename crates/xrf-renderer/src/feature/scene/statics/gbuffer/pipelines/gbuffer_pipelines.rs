use xrf_error::XrfResult;
use xrf_renderer_contract::StaticLayout;

use crate::feature::scene::quad_overdraw::quad_overdraw_pass::QuadOverdrawPass;
use crate::feature::scene::statics::draw::static_draw_permutation::StaticDrawPermutation;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_depth_test::GBufferDepthTest;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_frame_pipelines::GBufferFramePipelines;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_layouts::GBufferLayouts;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_pipeline::GBufferPipeline;
use crate::frame::readback::pick_target::PickTarget;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;

/// Static G-buffer pipelines, by batch.
pub(in crate::feature::scene::statics::gbuffer) struct GBufferPipelines {
  /// Draws of a frame without the inspections' code.
  pub plain: GBufferFramePipelines,
  /// Draws of a frame with the inspections' code.
  pub inspected: GBufferFramePipelines,
  /// Picks, one a batch in `StaticBatch::list_deferred` order, which write what is drawn instead of its shading.
  pub picks: Vec<wgpu::RenderPipeline>,
  /// Picks of the translucent surfaces that show, one a batch in `list_translucent_picks` order.
  pub translucent_picks: Vec<wgpu::RenderPipeline>,
  /// Overdraw counts for the debug view, one a batch of every class in `StaticBatch::list` order.
  pub overdraws: Vec<wgpu::RenderPipeline>,
  /// Triangle ids for the quad overdraw's debug view, one a batch in `StaticBatch::list_deferred` order, empty on a
  /// device that cannot name triangles.
  pub triangle_ids: Vec<wgpu::RenderPipeline>,
  /// Marks of the models with helpers, one a batch in `list_marked` order.
  pub marks: Vec<wgpu::RenderPipeline>,
}

impl GBufferPipelines {
  const PLAIN: StaticDrawPermutation = StaticDrawPermutation {
    is_inspected: false,
    ..StaticDrawPermutation::DEFAULT
  };
  const INSPECTED: StaticDrawPermutation = StaticDrawPermutation::DEFAULT;

  /// Lists the batches with models a helper can mark: the spawned models' deferred ones, not the translucent ones.
  pub(in crate::feature::scene::statics::gbuffer) fn list_marked() -> impl Iterator<Item = StaticBatch> {
    StaticBatch::list_deferred().filter(|batch| batch.layout == StaticLayout::Model)
  }

  /// Lists the batches a pick meets translucent surfaces in: both translucent classes, of every layout.
  pub(in crate::feature::scene::statics::gbuffer) fn list_translucent_picks() -> impl Iterator<Item = StaticBatch> {
    StaticBatch::list().filter(|batch| batch.class.is_translucent())
  }

  pub(in crate::feature::scene::statics::gbuffer) fn create(
    source: PipelineSource<'_>,
    layouts: GBufferLayouts<'_>,
  ) -> XrfResult<Self> {
    Ok(Self {
      plain: GBufferFramePipelines::create(source, layouts, Self::PLAIN)?,
      inspected: GBufferFramePipelines::create(source, layouts, Self::INSPECTED)?,
      picks: Self::create_picks(source, layouts, StaticBatch::list_deferred())?,
      translucent_picks: Self::create_picks(source, layouts, Self::list_translucent_picks())?,
      overdraws: Self::create_overdraws(source, layouts)?,
      triangle_ids: Self::create_triangle_ids(source, layouts)?,
      marks: Self::create_marks(source, layouts)?,
    })
  }

  /// Creates a pick of each of `batches`, with the inspections' code and its own depth.
  fn create_picks(
    source: PipelineSource<'_>,
    layouts: GBufferLayouts<'_>,
    batches: impl Iterator<Item = StaticBatch>,
  ) -> XrfResult<Vec<wgpu::RenderPipeline>> {
    batches
      .map(|batch| {
        let (fragment, depth): (&'static str, GBufferDepthTest) = match batch.class {
          StaticClass::CutOut => ("fs_pick_cut_out", GBufferDepthTest::NEAREST),
          class if class.is_translucent() => ("fs_pick_translucent", GBufferDepthTest::PULLED),
          _ => ("fs_pick_opaque", GBufferDepthTest::NEAREST),
        };

        source.get_render_pipeline(
          &GBufferPipeline {
            label: "static g-buffer",
            batch,
            fragment,
            permutation: Self::INSPECTED,
            targets: &[Some(PickTarget::FORMAT.into())],
            depth: Some(depth),
          }
          .describe(layouts),
        )
      })
      .collect()
  }

  /// Creates the overdraw pipelines, whose fragments each add one to the light target without a depth test.
  fn create_overdraws(source: PipelineSource<'_>, layouts: GBufferLayouts<'_>) -> XrfResult<Vec<wgpu::RenderPipeline>> {
    let counted: wgpu::ColorTargetState = wgpu::ColorTargetState {
      format: ViewTargets::LIGHT,
      blend: Some(wgpu::BlendState {
        color: wgpu::BlendComponent {
          src_factor: wgpu::BlendFactor::One,
          dst_factor: wgpu::BlendFactor::One,
          operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent::REPLACE,
      }),
      write_mask: wgpu::ColorWrites::ALL,
    };

    StaticBatch::list()
      .map(|batch| {
        source.get_render_pipeline(
          &GBufferPipeline {
            label: "static overdraw",
            batch,
            fragment: match batch.class {
              StaticClass::CutOut => "fs_overdraw_cut_out",
              _ => "fs_overdraw",
            },
            permutation: Self::PLAIN,
            targets: &[Some(counted.clone())],
            depth: None,
          }
          .describe(layouts),
        )
      })
      .collect()
  }

  /// Creates the triangle id pipelines, which write where the depth equals the one kept, as the G-buffer shades.
  fn create_triangle_ids(
    source: PipelineSource<'_>,
    layouts: GBufferLayouts<'_>,
  ) -> XrfResult<Vec<wgpu::RenderPipeline>> {
    if !source.device.features().contains(wgpu::Features::PRIMITIVE_INDEX) {
      return Ok(Vec::new());
    }

    StaticBatch::list_deferred()
      .map(|batch| {
        source.get_render_pipeline(
          &GBufferPipeline {
            label: "static triangle ids",
            batch,
            fragment: "fs_triangle_id",
            permutation: Self::PLAIN,
            targets: &[Some(QuadOverdrawPass::TRIANGLE_IDS.into())],
            depth: Some(GBufferDepthTest::KEPT),
          }
          .describe_in("static/triangle_ids", layouts),
        )
      })
      .collect()
  }

  /// Creates the mark pipelines, which mark a model only where its fragment is the one the frame kept.
  fn create_marks(source: PipelineSource<'_>, layouts: GBufferLayouts<'_>) -> XrfResult<Vec<wgpu::RenderPipeline>> {
    Self::list_marked()
      .map(|batch| {
        source.get_render_pipeline(
          &GBufferPipeline {
            label: "static helper marks",
            batch,
            fragment: "fs_helper_mark",
            permutation: Self::PLAIN,
            targets: &[Some(ViewTargets::MARKS.into())],
            depth: Some(GBufferDepthTest::KEPT),
          }
          .describe(layouts)
          .with_bind_group_layouts(&[
            Some(layouts.view),
            Some(layouts.texture),
            Some(layouts.draw),
            Some(layouts.marks),
          ]),
        )
      })
      .collect()
  }
}
