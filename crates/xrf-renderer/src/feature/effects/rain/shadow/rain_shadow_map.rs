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

/// Cover over the rain around the camera, drawn straight down as both engines draw their rain shadow map. It stops the
/// streaks and keeps what is under it dry.
///
/// It is one top-down map, widened to the wet reach where the wetting reaches past the engine's, with a pyramid of the
/// lowest and highest depth under each texel, reduced whenever the map is drawn.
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

  /// Centres the map over the camera, wide enough for the wetting's `reach` in metres or over the near square without
  /// one. Offers `scheduler` a draw where the map moved, changed width or the scene changed under it.
  pub(crate) fn offer(&mut self, frame: &ShadowFrame<'_>, reach: Option<f32>, scheduler: &mut TimeSliceScheduler) {
    // Twice the reach across and a twentieth more, since the camera may be half a step off the centre, rounded up to
    // whole 64 m.
    let width: f32 = reach.map_or(TopDownShape::RAIN_SHADOW_MAP.width, |reach| {
      (reach * 2.1 / 64.0).ceil().max(2.0) * 64.0
    });

    self.map.fit_width(width);
    self.map.offer(frame, scheduler);
  }

  /// Readies the draw `scheduler` granted, with its regions as views of `culls`, writing through `encoder`.
  pub(crate) fn commit(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    granted: (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    self.map.commit(encoder, frame, granted);
  }

  /// Returns the map's centre in `x` and `z`, its half width, and the height it is seen from.
  pub(crate) fn get_window(&self) -> Vec4 {
    self.map.get_window()
  }

  /// Returns the window of a cover not made yet.
  pub(crate) fn get_unmade_window() -> Vec4 {
    TopDownMap::get_unmade_window(TopDownShape::RAIN_SHADOW_MAP)
  }

  /// Returns the shape of a cover not made yet.
  pub(crate) fn get_unmade_shape() -> RainShadowShape {
    RainShadowShape::of(TopDownShape::RAIN_SHADOW_MAP)
  }

  pub(crate) fn get_shape(&self) -> RainShadowShape {
    RainShadowShape::of(self.map.get_shape())
  }

  /// Declares the map's draw and its pyramid's reduction where this frame's `commit` took a draw, and returns the depth
  /// and the pyramid in the graph.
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

      // Each level is a graph resource of its own: the cover is reduced into the first, and each level into the next.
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
  /// Forgets the abandoned frame's draw.
  fn abandon_frame(&mut self) {
    self.map.abandon_frame();
  }

  /// Draws the cover again at once after a cut, around the camera's new place.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Cut {
      self.map.cut();
    }
  }
}
