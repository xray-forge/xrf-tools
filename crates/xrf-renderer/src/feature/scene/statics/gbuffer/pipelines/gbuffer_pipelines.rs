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

/// The static G-buffer's pipelines, by batch.
pub(in crate::feature::scene::statics::gbuffer) struct GBufferPipelines {
  /// A frame's draws without the inspections' code.
  pub plain: GBufferFramePipelines,
  /// A frame's draws keeping it.
  pub inspected: GBufferFramePipelines,
  /// One a batch in `StaticBatch::list_deferred` order, writing what is drawn rather than how it looks.
  pub picks: Vec<wgpu::RenderPipeline>,
  /// One a batch in `list_translucent_picks` order, picking what of the translucent surfaces shows.
  pub translucent_picks: Vec<wgpu::RenderPipeline>,
  /// One a batch of every class, in `StaticBatch::list` order, counting what it draws for the overdraw's debug view.
  pub overdraws: Vec<wgpu::RenderPipeline>,
  /// One a batch in `StaticBatch::list_deferred` order, naming the triangle each pixel shades for the quad overdraw's
  /// debug view; none on a device that cannot name it.
  pub triangle_ids: Vec<wgpu::RenderPipeline>,
  /// One a batch in `list_marked` order, marking the models a view's helpers mark.
  pub marks: Vec<wgpu::RenderPipeline>,
}

impl GBufferPipelines {
  const PLAIN: StaticDrawPermutation = StaticDrawPermutation {
    is_shadow_draw: false,
    is_inspected: false,
    is_terrain_draw: false,
  };
  const INSPECTED: StaticDrawPermutation = StaticDrawPermutation {
    is_inspected: true,
    ..Self::PLAIN
  };

  /// The batches a helper marks models in: the spawned models' deferred ones, translucent models left unmarked.
  pub(in crate::feature::scene::statics::gbuffer) fn list_marked() -> impl Iterator<Item = StaticBatch> {
    StaticBatch::list_deferred().filter(|batch| batch.layout == StaticLayout::Model)
  }

  /// The batches a pick meets translucent surfaces in: either translucent class, of every layout.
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

  /// A pick of each of `batches`, which keeps the inspections' code and draws its own depth.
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

  /// Each fragment adds one into the light target, whatever stands in front of it.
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

  /// Each pixel names its triangle where its depth is the one kept, as the G-buffer shades it.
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

  /// A model is marked only where its fragment is the one the frame kept.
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
