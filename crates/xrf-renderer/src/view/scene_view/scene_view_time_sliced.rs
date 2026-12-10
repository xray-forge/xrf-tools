use crate::feature::effects::rain::shadow::rain_shadow_map::RainShadowMap;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::weather::wet::puddles::level_surface::LevelSurface;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::level_time::LevelTime;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::view::scene_features::SceneFeatures;
use crate::view::scene_view::SceneView;

impl SceneView {
  /// Offers `scheduler` what the view draws once in so many frames and wants this frame: the sun's cascades, the
  /// reflection probe's face, the rain shadow map, the level's surface and the sky's refill. `commit_time_sliced` then
  /// readies what was granted.
  pub(crate) fn offer_time_sliced(
    &mut self,
    scene: &LevelScene,
    device: &wgpu::Device,
    scheduler: &mut TimeSliceScheduler,
    view_layout: &wgpu::BindGroupLayout,
  ) {
    let casters: Vec<DynamicCasters> = Self::list_sun_casters(&self.features);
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
    let frame: ShadowFrame<'_> = ShadowFrame {
      scene: statics,
      camera: &shared.camera,
      settings: &shared.shadow_settings,
      sun_direction: shared.sun_direction,
      is_sunlit: shared.lighting.is_sunlit(),
      switches: shared.switches,
      sway: ShadowSway::of(statics, &features.wind, scene.get_time()),
      casters: &casters,
    };

    shadows.prepare_cascades(device, view_layout, &frame, scheduler);

    // The cube is for the traced reflections alone; the engine's reflect its own.
    if reflections.get_settings().is_drawn() {
      reflection_probe.offer(device, &frame, reflections.get_settings().probe, scheduler);
    } else {
      reflection_probe.rest();
    }

    // Out to the wet reach where the wetting reaches past the engine's.
    if rain.is_raining() || wet.is_wet() {
      rain_shadow_map
        .get_or_insert_with(|| RainShadowMap::new(device, top_down_view_layout))
        .offer(&frame, wet.get_reach(), scheduler);
    } else {
      *rain_shadow_map = None;
    }

    // The puddles seat on it.
    if wet.is_puddled() {
      level_surface
        .get_or_insert_with(|| LevelSurface::new(device, top_down_view_layout))
        .offer(&frame, scene.lights.get_fires(), scheduler);
    } else {
      *level_surface = None;
    }

    sky.offer_refill(scheduler, reflection_probe.is_active());
  }

  /// Readies what `scheduler` granted of the time-slice offers, each view it culls added to the view's shadow culls,
  /// and writes the top-down map positions. `encoder` records the readying. The movable objects take the culls' first
  /// slots, so the lists their last cull left stand where they were; `finish_shadow_culls` culls them once every view of
  /// the frame is added.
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
    let frame: ShadowFrame<'_> = ShadowFrame {
      scene: statics,
      camera: &shared.camera,
      settings: &shared.shadow_settings,
      sun_direction: shared.sun_direction,
      is_sunlit: shared.lighting.is_sunlit(),
      switches: shared.switches,
      sway: ShadowSway::of(statics, &features.wind, scene.get_time()),
      casters: &casters,
    };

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

  /// Readies the scene's light shadow faces `scheduler` granted of those every view of it asked for this frame, from
  /// this view's culling, each face a view of this view's shadow culls; `encoder` takes what readying them writes.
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
    let frame: ShadowFrame<'_> = ShadowFrame {
      scene: statics,
      camera: &self.shared.camera,
      settings: &self.shared.shadow_settings,
      sun_direction: self.shared.sun_direction,
      is_sunlit: self.shared.lighting.is_sunlit(),
      switches: self.shared.switches,
      sway: ShadowSway::of(statics, &self.features.wind, time),
      casters: &casters,
    };

    light_shadows.commit(device, encoder, &frame, (scheduler, &mut self.features.shadow_culls));
  }

  /// Makes the shadow culls' lists hold every view this frame added, then culls the movable objects into the slots
  /// whose kept lists no longer hold; `encoder` takes their draw arguments' resets.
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

  /// Lists what drawable kinds cast into the sun cascades as they move: grass cards and movable objects.
  fn list_sun_casters(features: &SceneFeatures) -> Vec<DynamicCasters> {
    features
      .grass
      .get_sun_casters()
      .into_iter()
      .chain(features.movable.get_sun_casters())
      .collect()
  }
}
