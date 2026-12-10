use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment,
  RasterPassBuilder,
};

use crate::feature::scene::pyramid::pyramid_reduction::PyramidReduction;
use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::scene::statics::draw::static_draw_bindings::StaticDrawBindings;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::gbuffer::static_gbuffer_draw::{StaticGBufferDraw, StaticGBufferPart};
use crate::feature::scene::statics::gbuffer::static_gbuffer_phase::StaticGBufferPhase;
use crate::feature::scene::statics::statics_feature::StaticsFeature;
use crate::feature::view::record::view_record::ViewRecord;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

impl StaticsFeature {
  /// Declares the scene's culls and G-buffer draws: what last frame's depth does not hide, culled and drawn; then,
  /// while it culls occlusion, this frame's depth reduced and what the first draw does not hide of the rest culled and
  /// drawn.
  pub(crate) fn add_gbuffer_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) {
    let Some(pyramid) = &self.pyramid else {
      return;
    };
    let ViewRecord { passes, statics, .. } = record;

    self.add_early_cull(graph, record);
    self.add_gbuffer_draw(graph, record, StaticGBufferPhase::First, statics.args);

    if self.cull.is_occluding == 0 {
      return;
    }

    passes.scene.pyramid.add_passes(
      &mut *graph,
      &mut *bindings,
      "depth pyramid",
      (pyramid, record.handles.depth),
      PyramidReduction::Farthest,
    );
    Self::add_late_cull(graph, record);
    self.add_gbuffer_draw(graph, record, StaticGBufferPhase::Late, statics.late);
  }

  /// Starts the view's arguments empty from the scene's templates, as each frame's cull does, then culls by last frame's
  /// depth.
  fn add_early_cull<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    ViewRecord {
      passes, view, statics, ..
    }: ViewRecord<'a>,
  ) {
    let cull: StaticCullParameters = statics.get_camera_cull();
    let params: &'a StaticCullUniform = &self.cull;
    let reset: [GraphBuffer; 4] = [statics.args_template, statics.args, statics.late_template, statics.late];

    graph
      .add_encoder_pass("cull reset")
      .buffer(reset[0], GraphBufferAccess::CopySource)
      .buffer(reset[1], GraphBufferAccess::CopyDestination)
      .buffer(reset[2], GraphBufferAccess::CopySource)
      .buffer(reset[3], GraphBufferAccess::CopyDestination)
      .record(move |context| {
        let [args_template, args, late_template, late] = reset.map(|buffer| context.get_buffer(buffer));
        let encoder: &mut wgpu::CommandEncoder = context.get_encoder();

        encoder.copy_buffer_to_buffer(args_template, 0, args, 0, StaticCullScratch::ARGS_SIZE);
        encoder.copy_buffer_to_buffer(late_template, 0, late, 0, StaticCullScratch::LATE_SIZE);
      });
    graph
      .add_compute_pass("cull")
      .parameters(&cull)
      .record(move |context| passes.scene.cull.record_early(context, view, &cull, params));
  }

  /// Culls what the early cull set aside by the depth pyramid just reduced.
  fn add_late_cull<'a>(
    graph: &mut FrameGraph<'a>,
    ViewRecord {
      passes, view, statics, ..
    }: ViewRecord<'a>,
  ) {
    let cull: StaticCullParameters = statics.get_camera_cull();
    let (late, late_dispatch): (GraphBuffer, GraphBuffer) = (statics.late, statics.late_dispatch);

    graph
      .add_encoder_pass("late cull dispatch")
      .buffer(late, GraphBufferAccess::CopySource)
      .buffer(late_dispatch, GraphBufferAccess::CopyDestination)
      .record(move |context| {
        let (late, dispatch) = (context.get_buffer(late), context.get_buffer(late_dispatch));

        passes
          .scene
          .cull
          .record_late_dispatch(context.get_encoder(), late, dispatch);
      });
    graph
      .add_compute_pass("late cull")
      .buffer(late_dispatch, GraphBufferAccess::Indirect)
      .parameters(&cull)
      .record(move |context| {
        let dispatch: &wgpu::Buffer = context.get_buffer(late_dispatch);

        passes.scene.cull.record_late(context, view, &cull, dispatch);
      });
  }

  /// Draws what `args` lists into the G-buffer, a pass a part, so the frame times them apart.
  fn add_gbuffer_draw<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    ViewRecord {
      passes,
      view,
      textures,
      handles: targets,
      statics,
      ..
    }: ViewRecord<'a>,
    phase: StaticGBufferPhase,
    args: GraphBuffer,
  ) {
    let draws: StaticDraws = statics.get_camera_draws();

    for &(name, part) in phase.list_passes() {
      let draw: StaticGBufferDraw = StaticGBufferDraw {
        is_inspected: self.is_inspected,
        is_prepassed: self.is_prepassed,
        part,
      };
      // The frame's first pass finds the targets as another frame left them.
      let (color, depth): (wgpu::LoadOp<wgpu::Color>, wgpu::LoadOp<f32>) = match (phase, part) {
        (StaticGBufferPhase::First, StaticGBufferPart::Depth) => {
          (wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), wgpu::LoadOp::Clear(0.0))
        }
        _ => (wgpu::LoadOp::Load, wgpu::LoadOp::Load),
      };
      let builder: RasterPassBuilder<'_, 'a> = targets
        .get_gbuffer()
        .into_iter()
        .fold(graph.add_raster_pass(name), |builder, texture| {
          builder.color(GraphColorAttachment::new(texture, color))
        })
        .depth(GraphDepthAttachment::new(targets.depth, depth))
        .buffer(args, GraphBufferAccess::Indirect);
      let builder: RasterPassBuilder<'_, 'a> = match part {
        StaticGBufferPart::Impostors => draws.declare_impostored(builder),
        StaticGBufferPart::Depth | StaticGBufferPart::Shading => draws.declare(builder),
      };

      builder.record(move |context| {
        let args: &wgpu::Buffer = context.get_buffer(args);

        passes.scene.gbuffer.record(
          context,
          StaticDrawBindings::new(view, &draws, textures),
          IndirectArgs::of(args),
          draw,
        );
      });
    }
  }
}
