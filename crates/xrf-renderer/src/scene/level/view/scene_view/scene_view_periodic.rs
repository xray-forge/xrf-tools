use crate::feature::effects::rain::cover::rain_cover::RainCover;
use crate::feature::scene::drawable::casters::per_frame_casters::PerFrameCasters;
use crate::feature::view::scene_features::SceneFeatures;
use crate::feature::weather::wet::puddles::level_surface::LevelSurface;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::periodic::periodic_scheduler::PeriodicScheduler;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::shadow::shadow_frame::ShadowFrame;
use crate::scene::level::shadow::shadow_sway::ShadowSway;
use crate::scene::level::view::scene_view::SceneView;
use crate::scene::static_scene::static_scene::StaticScene;

impl SceneView {
  /// Offers `scheduler` what the view draws once in so many frames and wants this frame: the sun's cascades, the
  /// surroundings' face, the rain cover, the level's surface and the sky's refill. `commit_periodic` then readies what
  /// was granted.
  pub(crate) fn offer_periodic(
    &mut self,
    scene: &LevelScene,
    device: &wgpu::Device,
    scheduler: &mut PeriodicScheduler,
    view_layout: &wgpu::BindGroupLayout,
  ) {
    let casters: Vec<PerFrameCasters> = Self::list_sun_casters(&self.features);
    let Self { shared, features, .. } = self;
    let SceneFeatures {
      shadows,
      rain_cover,
      level_surface,
      overhead_layout: overhead_view_layout,
      surroundings,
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
      surroundings.offer(device, &frame, reflections.get_settings().probe, scheduler);
    } else {
      surroundings.rest();
    }

    // Out to the wet reach where the wetting reaches past the engine's.
    if rain.is_raining() || wet.is_wet() {
      rain_cover
        .get_or_insert_with(|| RainCover::new(device, overhead_view_layout))
        .offer(&frame, wet.get_reach(), scheduler);
    } else {
      *rain_cover = None;
    }

    // The puddles seat on it.
    if wet.is_enhanced() {
      level_surface
        .get_or_insert_with(|| LevelSurface::new(device, overhead_view_layout))
        .offer(&frame, scene.lights.get_fires(), scheduler);
    } else {
      *level_surface = None;
    }

    sky.offer_refill(scheduler);
  }

  /// Readies what `scheduler` granted of what `offer_periodic` offered, which the frame's passes then draw, and writes
  /// where the overhead maps now stand; `encoder` takes what readying them writes, and the movable objects' culls into
  /// the cascades, which draw every frame.
  pub(crate) fn commit_periodic(
    &mut self,
    scene: &LevelScene,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    scheduler: &PeriodicScheduler,
  ) {
    let casters: Vec<PerFrameCasters> = Self::list_sun_casters(&self.features);
    let Self { shared, features, .. } = self;
    let SceneFeatures {
      shadows,
      rain_cover,
      level_surface,
      surroundings,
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

    shadows.commit_cascades(device, encoder, &frame, scheduler);
    movable.commit(device, encoder, statics, &shared.shadow_settings);

    if reflections.get_settings().is_drawn() {
      surroundings.commit(device, encoder, &frame, reflections.get_settings().probe, scheduler);
    }

    if let Some(rain_cover) = rain_cover {
      rain_cover.commit(device, encoder, &frame, scheduler);
    }

    if let Some(level_surface) = level_surface {
      level_surface.commit(device, encoder, &frame, scheduler);
    }

    sky.commit_refill(scheduler);
    self.follow_overhead_maps();
  }

  /// Readies the scene's light shadow faces `scheduler` granted of those every view of it asked for this frame, from
  /// this view's culling; `encoder` takes the copies a list growing makes.
  pub(crate) fn commit_scene_shadows(
    &self,
    scene: &mut LevelScene,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    scheduler: &PeriodicScheduler,
  ) {
    let time: LevelTime = scene.get_time();
    let casters: Vec<PerFrameCasters> = Self::list_sun_casters(&self.features);
    let LevelScene { statics, lights, .. } = scene;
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

    lights.commit_shadows(device, encoder, &frame, scheduler);
  }

  /// What the drawable kinds cast into the sun's cascades every frame: the grass's cards and the movable objects, each
  /// where it casts.
  fn list_sun_casters(features: &SceneFeatures) -> Vec<PerFrameCasters> {
    features
      .grass
      .get_sun_casters()
      .into_iter()
      .chain(features.movable.get_sun_casters())
      .collect()
  }
}
