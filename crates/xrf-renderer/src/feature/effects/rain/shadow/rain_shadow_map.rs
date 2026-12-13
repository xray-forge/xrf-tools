use xrf_math::glam::Vec4;
use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::feature::effects::rain::shadow::rain_shadow_shape::RainShadowShape;
use crate::feature::effects::rain::shadow::rain_shadow_textures::RainShadowTextures;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::top_down::top_down_map::TopDownMap;
use crate::feature::lighting::shadows::top_down::top_down_shape::TopDownShape;
use crate::feature::scene::pyramid::cover_pyramid::CoverPyramid;
use crate::feature::scene::pyramid::cover_pyramid_depth_parameters::CoverPyramidDepthParameters;
use crate::feature::scene::pyramid::cover_pyramid_level_parameters::CoverPyramidLevelParameters;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;

/// What stands over the rain around the camera, drawn straight down as both engines draw their rain shadow map, which
/// stops the streaks and keeps what is under it dry: one top-down map, fitted to the wet reach where the wetting
/// reaches past the engine's, and its pyramid of the lowest and highest under each texel, reduced whenever it is drawn.
pub(crate) struct RainShadowMap {
  map: TopDownMap,
  pyramid: CoverPyramid,
}

impl RainShadowMap {
  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
    let shape: TopDownShape = TopDownShape::RAIN_SHADOW_MAP;

    Self {
      map: TopDownMap::new(device, view_layout, shape),
      pyramid: CoverPyramid::new(device, "rain shadow map pyramid", shape.resolution),
    }
  }

  /// Centres it over the camera, out to `reach` metres where the wetting reaches that far and over the near square
  /// otherwise, and offers `scheduler` a draw where it moved, changed width or the scene changed under it.
  pub(crate) fn offer(&mut self, frame: &ShadowFrame<'_>, reach: Option<f32>, scheduler: &mut TimeSliceScheduler) {
    // Twice the reach across and a twentieth more, as the camera stands up to half a step off the centre, in whole
    // 64 m.
    let width: f32 = reach.map_or(TopDownShape::RAIN_SHADOW_MAP.width, |reach| {
      (reach * 2.1 / 64.0).ceil().max(2.0) * 64.0
    });

    self.map.fit_width(width);
    self.map.offer(frame, scheduler);
  }

  /// Readies the draw `scheduler` granted, its regions views of `culls`; `encoder` takes what readying it writes.
  pub(crate) fn commit(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    granted: (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    self.map.commit(encoder, frame, granted);
  }

  /// Its centre in `x` and `z`, its half width, and the height it is seen from.
  pub(crate) fn get_window(&self) -> Vec4 {
    self.map.get_window()
  }

  /// The window of a cover not made yet.
  pub(crate) fn get_unmade_window() -> Vec4 {
    TopDownMap::get_unmade_window(TopDownShape::RAIN_SHADOW_MAP)
  }

  /// The shape of a cover not made yet.
  pub(crate) fn get_unmade_shape() -> RainShadowShape {
    RainShadowShape::of(TopDownShape::RAIN_SHADOW_MAP)
  }

  pub(crate) fn get_shape(&self) -> RainShadowShape {
    RainShadowShape::of(self.map.get_shape())
  }

  /// Declares its draw and its pyramid's reduction where this frame's `commit` took it, and answers its depth
  /// and pyramid as the graph knows them.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) -> RainShadowTextures {
    let ViewRecord { passes, .. } = record;
    let depth: GraphTexture = bindings.import_view(&mut *graph, "rain shadow map", &self.map.depth);

    if self.map.is_due() {
      self
        .map
        .add_passes(GraphDeclaration::new(graph, bindings, runtime), record, depth, None);

      // Each level as its own resource, the cover reduced into the first and each into the next.
      let level_views: Vec<GraphTexture> = self
        .pyramid
        .level_views
        .iter()
        .map(|view| bindings.import_view(&mut *graph, "rain shadow map pyramid level", view))
        .collect();
      let first: CoverPyramidDepthParameters = CoverPyramidDepthParameters {
        source_depth: depth,
        cover_level: level_views[0],
      };
      let levels: Vec<CoverPyramidLevelParameters> = level_views
        .windows(2)
        .map(|pair| CoverPyramidLevelParameters {
          cover_source: pair[0],
          cover_level: pair[1],
        })
        .collect();
      let pyramid: &CoverPyramid = &self.pyramid;

      levels
        .iter()
        .fold(
          graph.add_compute_pass("rain shadow map pyramid").parameters(&first),
          |builder, level| builder.parameters(level),
        )
        .record(move |context| passes.scene.pyramid.record_cover(context, pyramid, &first, &levels));
    }

    RainShadowTextures {
      depth,
      pyramid: bindings.import_view(&mut *graph, "rain shadow map pyramid", &self.pyramid.view),
    }
  }
}

impl ViewFeature for RainShadowMap {
  /// Forgets that the frame drew it.
  fn abandon_frame(&mut self) {
    self.map.abandon_frame();
  }

  /// Draws the cover again at once after a cut, about where the camera stands now.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Cut {
      self.map.cut();
    }
  }
}
