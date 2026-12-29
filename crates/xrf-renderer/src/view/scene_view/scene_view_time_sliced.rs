use xrf_renderer_core::FrameEncoder;

use crate::feature::effects::rain::shadow::rain_shadow_map::RainShadowMap;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::weather::wet::puddles::level_surface::LevelSurface;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::level_time::LevelTime;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::view::scene_features::SceneFeatures;
use crate::view::scene_view::SceneView;

impl SceneView {
  /// Offers `scheduler` the view's time-sliced work for this frame: the sun's cascades, a reflection probe face, the
  /// rain shadow map, the level's surface and the sky's refill.
  ///
  /// `commit_time_sliced` then prepares what was granted.
  pub(crate) fn offer_time_sliced(
    &mut self,
    scene: &LevelScene,
    device: &wgpu::Device,
    scheduler: &mut TimeSliceScheduler,
    view_layout: &wgpu::BindGroupLayout,
  ) {
    let casters: Vec<DynamicCasters> = Self::list_sun_casters(&self.features);
    let is_surface_read: bool = self.features.is_level_surface_read();
    let Self { shared, features, .. } = self;
    let SceneFeatures {
      shadows,
      rain_shadow_map,
      level_surface,
      top_down_layout: top_down_view_layout,
      reflection_probe,
      reflections,
      rain,
      wet,
      sky,
      ..
    } = features;
    let statics: &StaticScene = &scene.statics;
    let frame: ShadowFrame<'_> = ShadowFrame::of(
      shared,
      statics,
      ShadowSway::of(statics, &features.wind, scene.get_time()),
      &casters,
    );

    shadows.prepare_cascades(device, view_layout, &frame, scheduler);

    // Only traced reflections read the cube; the engine's reflections use their own.
    if reflections.get_settings().is_drawn() {
      reflection_probe.offer(device, &frame, reflections.get_settings().probe, scheduler);
    } else {
      reflection_probe.rest();
    }

    // Covers the wet surfaces' reach when it is larger than the engine's.
    if rain.is_raining() || wet.is_wet() {
      rain_shadow_map
        .get_or_insert_with(|| RainShadowMap::new(device, top_down_view_layout))
        .offer(&frame, wet.get_reach(), scheduler);
    } else {
      *rain_shadow_map = None;
    }

    if is_surface_read {
      level_surface
        .get_or_insert_with(|| LevelSurface::new(device, top_down_view_layout))
        .offer(&frame, scene.lights.get_fires(), scheduler);
    } else {
      *level_surface = None;
    }

    sky.offer_refill(
      scheduler,
      reflection_probe.is_active(),
      reflection_probe.is_completing(),
    );
  }

  /// Prepares the time-sliced work `scheduler` granted, adds its views to the view's shadow culls, and updates the
  /// top-down map positions.
  ///
  /// Movable objects take the culls' first slots, so the lists kept from their last cull stay in place.
  /// `finish_shadow_culls` culls them once every view of the frame is added.
  pub(crate) fn commit_time_sliced(
    &mut self,
    scene: &LevelScene,
    encoder: &mut FrameEncoder,
    scheduler: &TimeSliceScheduler,
  ) {
    let casters: Vec<DynamicCasters> = Self::list_sun_casters(&self.features);
    let Self { shared, features, .. } = self;
    let SceneFeatures {
      shadow_culls,
      shadows,
      rain_shadow_map,
      level_surface,
      reflection_probe,
      reflections,
      sky,
      movable,
      ..
    } = features;
    let statics: &StaticScene = &scene.statics;
    let frame: ShadowFrame<'_> = ShadowFrame::of(
      shared,
      statics,
      ShadowSway::of(statics, &features.wind, scene.get_time()),
      &casters,
    );

    shadow_culls.begin(statics.cull.get_list_bytes());
    movable.add_slots(shadow_culls, &shared.shadow_settings);
    shadows.commit_cascades(encoder, &frame, (scheduler, shadow_culls));

    if reflections.get_settings().is_drawn() {
      reflection_probe.commit(
        encoder,
        &frame,
        reflections.get_settings().probe,
        (scheduler, shadow_culls),
      );
    }

    if let Some(rain_shadow_map) = rain_shadow_map {
      rain_shadow_map.commit(encoder, &frame, (scheduler, shadow_culls));
    }

    if let Some(level_surface) = level_surface {
      level_surface.commit(encoder, &frame, (scheduler, shadow_culls));
    }

    sky.commit_refill(scheduler);
    self.follow_top_down_maps();
  }

  /// Prepares the scene's light shadow faces that `scheduler` granted out of all its views' requests, each as a view in
  /// this view's shadow culls.
  pub(crate) fn commit_scene_shadows(
    &mut self,
    scene: &mut LevelScene,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    scheduler: &TimeSliceScheduler,
  ) {
    let time: LevelTime = scene.get_time();
    let casters: Vec<DynamicCasters> = Self::list_sun_casters(&self.features);
    let LevelScene {
      statics, light_shadows, ..
    } = scene;
    let frame: ShadowFrame<'_> = ShadowFrame::of(
      &self.shared,
      statics,
      ShadowSway::of(statics, &self.features.wind, time),
      &casters,
    );

    light_shadows.commit(device, encoder, &frame, (scheduler, &mut self.features.shadow_culls));
  }

  /// Sizes the shadow culls' lists for every view added this frame, then culls movable objects into the slots whose
  /// kept lists are outdated.
  pub(crate) fn finish_shadow_culls(&mut self, scene: &LevelScene, device: &wgpu::Device, encoder: &mut FrameEncoder) {
    let SceneFeatures {
      shadow_culls,
      shadows,
      movable,
      statics,
      ..
    } = &mut self.features;

    shadow_culls.reserve(device);
    movable.commit(
      encoder,
      shadow_culls,
      (&scene.statics, statics.get_cull()),
      &shadows.get_drawn_cascades(DrawableKind::Movable),
    );
  }

  /// Lists the moving casters of the sun cascades: grass cards and movable objects.
  fn list_sun_casters(features: &SceneFeatures) -> Vec<DynamicCasters> {
    features
      .grass
      .get_sun_casters()
      .into_iter()
      .chain(features.movable.get_sun_casters())
      .collect()
  }
}
