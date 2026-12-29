mod statics_feature_gbuffer;

use xrf_math::EPS_S;
use xrf_math::glam::{Mat4, UVec4, Vec2, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderDebugView, RenderViewOptions, StaticLayout};
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment,
  GraphTexture, RasterPassBuilder,
};

use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::scene::statics::cull::static_occlusion_uniform::StaticOcclusionUniform;
use crate::feature::scene::statics::cull::static_view_cull::StaticViewCull;
use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::scene::statics::draw::static_draw_bindings::StaticDrawBindings;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::feature::scene::wind::wind_uniform::WindUniform;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::readback::stats_readback::StatsReadback;
use crate::frame::targets::depth_pyramid::DepthPyramid;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;
use crate::scene::static_scene::static_scene::StaticScene;

/// Scale of the camera's lens for the frustum a sun cascade keeps trees in. It is about a third wider each way at the
/// usual lenses, so a camera turning between the trees' redraws still finds their shadows drawn.
pub(crate) const RECEIVER_WIDEN: f32 = 0.6;

/// Static scene as the view culls and draws it, with the depth pyramid for the next frame's occlusion.
pub(crate) struct StaticsFeature {
  cull: StaticCullUniform,
  /// Lists and arguments of the camera cull, made at the view's first cull with the size of the scene's lists.
  camera: Option<StaticViewCull>,
  occlusion: StaticOcclusionUniform,
  /// Pyramid of the farthest depth over the frame's targets.
  pyramid: Option<DepthPyramid>,
  /// View and projection of the depth in the pyramid, `None` until one was reduced.
  history: Option<(Mat4, Mat4)>,
  /// View and projection of this frame.
  matrices: (Mat4, Mat4),
  stats: StatsReadback,
  is_wallmarked: bool,
  /// Whether the view inspects its surfaces, drawn with the inspections' code.
  is_inspected: bool,
  /// Whether the opaque surfaces' depth is drawn before their shading this frame.
  is_prepassed: bool,
  /// Whether the view shows its overdraw, drawing its surfaces again to count them.
  is_overdrawn: bool,
  /// Whether the view shows its quad overdraw, drawing its surfaces again to name each pixel's triangle.
  is_quad_overdrawn: bool,
}

impl StaticsFeature {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      cull: StaticCullUniform::default(),
      camera: None,
      occlusion: bytemuck::Zeroable::zeroed(),
      pyramid: None,
      history: None,
      matrices: (Mat4::IDENTITY, Mat4::IDENTITY),
      stats: StatsReadback::new(device),
      is_wallmarked: false,
      is_inspected: true,
      is_prepassed: false,
      is_overdrawn: false,
      is_quad_overdrawn: false,
    }
  }

  /// Takes over the depth pyramid of `last`, which holds no depth to test against, and its cull's buffers, which every
  /// cull fills whole.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.pyramid = last.pyramid;
    self.camera = last.camera;
  }

  /// Makes the depth pyramid for new targets of `width` by `height`. A pyramid of another size holds no depth to test
  /// this frame against.
  pub(crate) fn fit(&mut self, device: &wgpu::Device, (width, height): (u32, u32)) {
    self.pyramid = Some(DepthPyramid::new(device, width, height));
    self.history = None;
  }

  /// Prepares this frame's cull of `statics` through `view` over a `width` by `height` frame, and its occlusion test.
  pub(crate) fn prepare(
    &mut self,
    device: &wgpu::Device,
    statics: &StaticScene,
    options: &RenderViewOptions,
    view: &CameraView,
    (width, height): (u32, u32),
  ) {
    if !options.features.is_occlusion_culled {
      self.history = None;
    }

    StaticViewCull::fit(&mut self.camera, device, statics.cull.get_list_bytes());

    // Screen size in the engine's terms: the viewport's pixels, widened for a lens narrower than its 90 degrees. An
    // orthographic view is drawn at its finest in any case.
    let field_of_view: f32 = view.get_field_of_view().unwrap_or(90.0);
    let screen: f32 =
      (width * height) as f32 * (90.0 / field_of_view.max(1.0)).powi(2) * (EPS_S + options.features.lod.geometry_lod);
    let threshold = |area: f32| -> f32 { (area / 3.0).powi(2) / screen };

    self.cull = StaticCullUniform {
      cluster_count: statics.geometry.get_cluster_count(),
      row_count: statics.geometry.get_row_count(),
      batch_count: StaticBatch::COUNT as u32,
      impostor_count: statics.geometry.get_impostor_count(),
      glod_start: threshold(options.features.lod.ssa_glod_start),
      glod_end: threshold(options.features.lod.ssa_glod_end),
      discard_below: options.features.lod.ssa_discard.powi(2) / screen,
      candidate_capacity: statics.cull.get_list_capacity(),
      is_occluding: u32::from(options.features.is_occlusion_culled),
      lod_a: threshold(options.features.lod.ssa_a),
      lod_b: threshold(options.features.lod.ssa_b),
      is_impostors: u32::from(options.features.lod.is_impostors),
      pad: UVec4::ZERO,
      lod_origin: view.position.extend(if view.is_orthographic() { 0.0 } else { 1.0 }),
      receivers: Self::get_receivers(view),
    };
    self.matrices = (view.view, view.projection);
    self.is_wallmarked = options.show.is_wallmarked;
    self.is_inspected = options.is_inspecting_surfaces();
    // An inspection cuts surfaces the depth pass would draw whole, such as the faces between a wireframe's edges.
    self.is_prepassed = options.features.is_depth_prepassed && !self.is_inspected;
    self.is_overdrawn = options.mode.debug_view == RenderDebugView::Overdraw;
    self.is_quad_overdrawn = options.mode.debug_view == RenderDebugView::QuadOverdraw;

    if let Some(pyramid) = &self.pyramid {
      let (history_view, history_projection): (Mat4, Mat4) = self.history.unwrap_or(self.matrices);

      self.occlusion = StaticOcclusionUniform {
        view: history_view,
        projection: history_projection,
        size: Vec2::new(pyramid.width as f32, pyramid.height as f32),
        levels: pyramid.levels,
        has_history: u32::from(self.history.is_some()),
      };
    }
  }

  /// Returns the planes a sun cascade keeps trees within (`StaticCullUniform::receivers`): the camera's frustum through
  /// a lens widened by `RECEIVER_WIDEN`, its four sides and the plane through the eye, with the last one unset.
  pub(crate) fn get_receivers(view: &CameraView) -> [Vec4; 6] {
    let mut projection: Mat4 = view.projection;

    projection.x_axis.x *= RECEIVER_WIDEN;
    projection.y_axis.y *= RECEIVER_WIDEN;

    let matrix: Mat4 = projection * view.view;
    let rows: [Vec4; 4] = [matrix.row(0), matrix.row(1), matrix.row(2), matrix.row(3)];
    let forward: Vec3 = (-view.view.inverse().z_axis.truncate()).normalize_or_zero();
    let side = |plane: Vec4| plane / plane.truncate().length().max(f32::EPSILON);

    [
      side(rows[3] + rows[0]),
      side(rows[3] - rows[0]),
      side(rows[3] + rows[1]),
      side(rows[3] - rows[1]),
      forward.extend(-forward.dot(view.position)),
      Vec4::ZERO,
    ]
  }

  /// Returns this frame's cull parameters, which every cull for the view shares.
  pub(crate) fn get_cull(&self) -> &StaticCullUniform {
    &self.cull
  }

  /// Returns this frame's depth pyramid for a cull after the G-buffer: the view, the pyramid's shape, and whether it
  /// was reduced this frame, which only an occlusion cull does.
  pub(crate) fn get_frame_occlusion(&self) -> StaticOcclusionUniform {
    StaticOcclusionUniform {
      view: self.matrices.0,
      projection: self.matrices.1,
      ..self.occlusion
    }
    .with_history(self.cull.is_occluding != 0)
  }

  /// Returns whether a frame can be drawn, which needs the pyramid made with the targets.
  pub(crate) fn is_ready(&self) -> bool {
    self.pyramid.is_some()
  }

  /// Keeps this frame's camera as the pyramid's, while the view culls occlusion.
  pub(crate) fn begin_frame(&mut self) {
    if self.cull.is_occluding != 0 {
      self.history = Some(self.matrices);
    }
  }

  /// Imports the static scene's handles for this frame, or returns `None` before the pyramid is made or the view first
  /// culled.
  pub(crate) fn import<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    statics: &'a StaticScene,
    wind: &WindUniform,
  ) -> Option<StaticSceneHandles> {
    let pyramid: &'a DepthPyramid = self.pyramid.as_ref()?;

    Some(StaticSceneHandles::import(
      GraphDeclaration::new(graph, bindings, runtime),
      statics,
      self.camera.as_ref()?,
      &pyramid.view,
      &self.cull,
      &self.occlusion,
      wind,
    ))
  }

  /// Returns the draw arguments a forward pass replays: the early phase's, and the late phase's where occlusion culls.
  pub(crate) fn get_draw_args(&self, scene: &StaticSceneHandles) -> StaticDrawArgs {
    StaticDrawArgs::new(scene.args, (self.cull.is_occluding != 0).then_some(scene.late))
  }

  /// Declares the overdraw count while the view shows it. The frame's draws are replayed into `light`, which holds 0
  /// then, and each surface adds one over every pixel it covers.
  pub(crate) fn add_overdraw_pass<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    ViewRecord {
      passes,
      view,
      textures,
      statics,
      ..
    }: ViewRecord<'a>,
    light: GraphTexture,
  ) {
    let scene: &StaticSceneHandles = &statics;
    if !self.is_overdrawn {
      return;
    }

    let draws: StaticDraws = scene.get_camera_draws();
    let args: StaticDrawArgs = self.get_draw_args(scene);
    let builder: RasterPassBuilder<'_, 'a> = args.declare(
      graph
        .add_raster_pass("overdraw")
        .color(GraphColorAttachment::new(light, wgpu::LoadOp::Load)),
    );

    draws.declare(builder).record(move |context| {
      let args: Vec<&wgpu::Buffer> = args.resolve(context);

      passes
        .scene
        .gbuffer
        .record_overdraw(context, StaticDrawBindings::new(view, &draws, textures), &args);
    });
  }

  /// Returns whether the view shows its quad overdraw, for which the static scene and the drawable kinds write triangle
  /// ids.
  pub(crate) fn is_quad_overdrawn(&self) -> bool {
    self.is_quad_overdrawn
  }

  /// Declares the static scene's part of the quad overdraw, which replays the frame's deferred draws over its depth
  /// into a cleared `triangle_ids`.
  pub(crate) fn add_triangle_ids<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    ViewRecord {
      passes,
      view,
      textures,
      handles: targets,
      statics,
      ..
    }: ViewRecord<'a>,
    triangle_ids: GraphTexture,
  ) {
    let scene: &StaticSceneHandles = &statics;
    let draws: StaticDraws = scene.get_camera_draws();
    let args: StaticDrawArgs = self.get_draw_args(scene);
    let builder: RasterPassBuilder<'_, 'a> = args.declare(
      graph
        .add_raster_pass("triangle ids")
        .color(GraphColorAttachment::new(
          triangle_ids,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .depth(GraphDepthAttachment::new_read_only(targets.depth)),
    );

    draws.declare(builder).record(move |context| {
      let args: Vec<&wgpu::Buffer> = args.resolve(context);

      passes
        .scene
        .gbuffer
        .record_triangle_ids(context, StaticDrawBindings::new(view, &draws, textures), &args);
    });
  }

  /// Declares the readback of the cull's counts, an effect the graph cannot see, for a report a frame or more later.
  pub(crate) fn add_stats_pass<'a>(&'a self, graph: &mut FrameGraph<'a>, scene: &StaticSceneHandles) {
    let args: GraphBuffer = scene.args;

    graph
      .add_encoder_pass("stats")
      .buffer(args, GraphBufferAccess::CopySource)
      .keep()
      .record(move |context| {
        let args: &wgpu::Buffer = context.get_buffer(args);

        self
          .stats
          .record(context.get_encoder(), args, StaticCullScratch::STATS_OFFSET);
      });
  }

  /// Declares the wall marks' draw into the G-buffer's albedo before any light, while they are shown.
  pub(crate) fn add_wallmark_passes<'a>(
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
  ) {
    let scene: &StaticSceneHandles = &statics;
    if !self.is_wallmarked {
      return;
    }

    let args: StaticDrawArgs = self.get_draw_args(scene);
    let layouts: [StaticDrawParameters; StaticLayout::COUNT] = scene.get_camera_draws().layouts;

    StaticDraws::declare_layouts(
      args
        .declare(graph.add_raster_pass("wall marks"))
        .color(GraphColorAttachment::new(targets.albedo, wgpu::LoadOp::Load))
        .depth(GraphDepthAttachment::new_read_only(targets.depth)),
      &layouts,
    )
    .record(move |context| {
      let args: Vec<&wgpu::Buffer> = args.resolve(context);

      passes
        .effects
        .translucency
        .record_wallmarks(context, StaticLayoutBindings::new(view, &layouts, textures), &args);
    });
  }

  /// Returns the camera cull's draw arguments, followed by its counts (`StaticCullScratch::STATS_OFFSET`), or `None`
  /// before the first cull.
  #[cfg(test)]
  pub(crate) fn get_camera_args(&self) -> Option<&wgpu::Buffer> {
    self.camera.as_ref().map(|camera| &camera.args)
  }

  /// Returns the latest counts read back: clusters and triangles kept, then clusters and triangles occluded.
  pub(crate) fn take_stats(&mut self) -> [u32; 4] {
    self.stats.take()
  }
}

impl ViewFeature for StaticsFeature {
  /// Requests the readback of this frame's counts.
  fn end_frame(&mut self) {
    self.stats.request();
  }

  /// Drops the frame's counts and forgets its camera, since the pyramid never reduced its depth.
  fn abandon_frame(&mut self) {
    self.history = None;
    self.stats.abandon();
  }
}
