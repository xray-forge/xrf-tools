use std::time::Instant;

use xrf_math::glam::{Mat4, Vec4};
use xrf_renderer_contract::{
  CameraFrustum, RenderLightLevel, RenderRect, RenderViewOptions, RenderWaterMode, RenderWaterSettings,
};
use xrf_renderer_core::FrameEncoder;

use crate::feature::effects::flares::sun_sprite::SunSprite;
use crate::feature::effects::rain::rain_uniform::RainUniform;
use crate::feature::effects::rain::rings::drop_rings::DropRings;
use crate::feature::effects::rain::shadow::rain_shadow_map::RainShadowMap;
use crate::feature::image::present::present_inputs::PresentInputs;
use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::lights::asks::light_gates::LightGates;
use crate::feature::lighting::lights::asks::lights_frame::LightsFrame;
use crate::feature::scene::drawable::draw::drawable_kind_source::DrawableKindSource;
use crate::feature::scene::grass::grass_view_frame::GrassViewFrame;
use crate::feature::scene::grass::slots::grass_slot_value::GrassSlotValue;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::tracing::sun_trace::sun_trace_feature::SunTraceFeature;
use crate::feature::tracing::view_tlas::view_tlas_contents::ViewTlasContents;
use crate::feature::view::frame_lighting::lighting_frame::LightingFrame;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::view::top_down_windows::TopDownWindows;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::weather::fog::fog_feature::FogFeature;
use crate::feature::weather::water::water_frame::WaterFrame;
use crate::feature::weather::wet::puddles::level_surface::LevelSurface;
use crate::feature::weather::wet::puddles::surface_window::SurfaceWindow;
use crate::feature::weather::wet::wet_clock::WetClock;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::view_targets::ViewTargets;
use crate::frame::view_time::ViewTime;
use crate::scene::level::level_prepare::LevelPrepare;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::trace::drawable_trace_instance::DrawableTraceInstance;
use crate::scene::texture::texture_cache::TextureCache;
use crate::view::scene_features::SceneFeatures;
use crate::view::scene_view::SceneView;

impl SceneView {
  /// Prepares the units driven by the weather: shadow maps, effects, sky, water, wind, rain, wet surfaces and bloom.
  ///
  /// Returns the lighting's sky inputs. The effects' flares give the sky its sun.
  pub(super) fn prepare_weather(
    &mut self,
    scene: &LevelScene,
    frame: &ViewPrepare<'_>,
    level: &LevelPrepare,
    now: Instant,
  ) -> LightingFrame {
    xrf_profiler::scope!("prepare weather");

    let (device, options, lighting) = (frame.device, frame.options, frame.lighting);
    let time: ViewTime = level.time;
    let size: Option<(u32, u32)> = self.targets.as_ref().map(|targets| (targets.width, targets.height));

    self.features.shadows.prepare(
      device,
      (options.features.shadows.get_cascade_count() > 0).then_some(options.features.shadows.resolution),
    );

    let sun_sprite: Option<SunSprite> = self.stages.effects.prepare(frame, level, now);

    self.features.sky.prepare(frame, sun_sprite, &scene.environments.1);
    self.features.water.prepare(
      device,
      options,
      WaterFrame {
        targets: self.targets.as_ref(),
        has_water: scene.statics.has_water(),
        tiles: Self::get_water_tiles(scene, frame, level),
        intensity: lighting.water_intensity,
        wind: lighting.wind,
        rain: lighting.rain.map_or(0.0, |rain| rain.density),
        time,
      },
    );
    self.features.wind.prepare(options, lighting, time);

    // Rain is prepared before the wet surfaces, which follow it, and reads the wind blown by this frame's ambient
    // effects.
    let windows: TopDownWindows = self.get_top_down_windows();
    let falling: Option<RainUniform> = self.features.rain.prepare(frame, level.gust, time, windows);

    self.features.rain.follow_display(self.shared.display);
    // Splashes, flow and ripples on wet surfaces use the rain's clock while it falls; their drift uses the view's.
    let wet_clock: WetClock = WetClock {
      splashes: match falling {
        Some(_) => self.features.rain.get_clock(),
        None => time.now.get_seconds(),
      },
      view: time,
    };

    self.features.wet.prepare(
      frame,
      &level.wetness,
      falling.as_ref(),
      wet_clock,
      windows,
      self.shared.resolve.noise_frame,
    );
    self.follow_rain_surfaces(windows);

    // Rings of refractive drops on the level water's map, which ripple the water and the puddles.
    let rings: DropRings = DropRings {
      tile: self.features.rain.get_rings(),
      reach: options.features.rain.ring_distance,
      strength: options.features.rain.ring_strength,
      aim: self.features.rain.get_aim(),
    };

    self.features.water.follow_rings(rings);
    self.features.wet.follow_rings(rings);

    let lighting_frame: LightingFrame = self.features.sky.get_lighting_frame(frame, &self.shared, time.now);

    self
      .features
      .bloom
      .prepare(frame.passes, options, lighting.engine, size);

    lighting_frame
  }

  /// Prepares the scene's units: the static cull, the grass and the views drawn outside the viewport.
  ///
  /// Returns the lights seen at the cull's levels of detail, which the scene settles together with every other view's.
  /// The grass reads the cull's discard, avoids last frame's puddles, and casts shadows through the trace or the
  /// cascades.
  pub(super) fn prepare_scene(
    &mut self,
    scene: &LevelScene,
    frame: &ViewPrepare<'_>,
    lighting_frame: &LightingFrame,
    level: &LevelPrepare,
  ) -> LightAsks {
    xrf_profiler::scope!("prepare scene");

    let (device, options, lighting, view) = (frame.device, frame.options, frame.lighting, frame.view);
    let time: ViewTime = level.time;

    self
      .features
      .statics
      .prepare(device, &scene.statics, options, view, frame.drawn);

    let is_scene_traced: bool = frame.passes.tracing.scene_trace.is_traced() && scene.trace.is_some();
    let is_traced: bool = options.is_light_traced() && is_scene_traced;
    // Sun cascades are used when requested, unless the sun is traced.
    let is_sun_traced: bool =
      is_traced && SunTraceFeature::is_asked(options, &self.shared.lighting, self.shared.resolve);
    let is_cascaded: bool = options.features.shadows.get_cascade_count() > 0 && !is_sun_traced;

    let grass: GrassViewFrame<'_> = GrassViewFrame {
      camera: view,
      discard_below: self.features.statics.get_cull().discard_below,
      // The grass reads the wind blown by this frame's ambient effects.
      time,
      is_windy: lighting.trees.is_some(),
      strength: level.gust.strength,
      foliage: self.features.wind.get_values(),
      // Last frame's puddles, where no grass is planted, since the level's surface is drawn after the grass.
      puddles: LevelSurface::get_grass_puddles(
        self.features.level_surface.as_ref(),
        &frame.passes.fallback_textures.color,
        &self.features.wet,
      ),
      is_traced,
      // The water is already prepared, with the weather's units.
      is_reflected: is_scene_traced && self.features.water.is_fully_traced(),
      is_reflection_asked: is_scene_traced && self.features.water.is_full_trace_asked(),
      cascade_reach: is_cascaded
        .then(|| {
          options
            .features
            .shadows
            .get_reach(options.features.grass.shadow_cascades)
        })
        .flatten(),
      slot_value: GrassSlotValue::of(options.mode.debug_view),
      benders: &scene.grass_benders,
    };

    self
      .features
      .grass
      .prepare(device, scene.grass.get_level(), &options.features.grass, &grass);
    self
      .features
      .water
      .follow_grass_cards(self.features.grass.get_trace_uniform().card_reach);
    self
      .features
      .movable
      .prepare(&scene.statics, is_cascaded.then_some(&options.features.shadows));

    let sway_amplitude: f32 = self.features.wind.get_sway_amplitude();
    let frame_lights: LightsFrame = LightsFrame {
      camera: *view,
      settings: options.features.lights,
      engine: lighting.engine,
      lod: (
        self.features.statics.get_cull().glod_start,
        self.features.statics.get_cull().glod_end,
      ),
      sway_amplitude,
      casters: self.features.grass.get_light_casters(),
      is_linear: options.is_light_linear(),
      is_specular_linear: options.is_specular_linear(),
      anchor: (options.get_physical_light_level() == Some(RenderLightLevel::Anchored))
        .then(|| lighting.get_ambient(&options.features.light_scales)),
      is_falloff_inverse_square: options.is_falloff_inverse_square(),
      light_scale: lighting_frame.light_units.local
        * lighting_frame.light_units.light_gain
        * lighting_frame.exposure.pre_exposure.current,
      time: time.now,
      is_cut: self.features.resolve.is_camera_cut(),
    };
    let lights: LightAsks = LightAsks::pick(
      &scene.lights,
      frame_lights,
      LightGates {
        campfire_shares: &scene.campfire_shares,
        slow_zones: &scene.slow_zones,
        is_detector_hidden_lit: scene.is_detector_hidden_lit,
      },
    )
    .with_directional(&lighting.directional_lights);

    self.shared.camera = *view;
    self.shared.first_person = frame.first_person;
    self.shared.sun_direction = lighting.get_sun_direction();
    // Views outside the viewport draw the static scene textured, with the view's bump setting and hemisphere strength,
    // and never with parallax.
    self.shared.switches = Vec4::new(
      1.0,
      u32::from(options.mode.is_normal_mapped) as f32,
      options.features.hemi_strength,
      0.0,
    );
    self.shared.shadow_settings = options.features.shadows.clone();
    self.shared.foliage_shadow_strength = options.features.grass.foliage.get_shadow_strength();
    self.shared.is_wireframe = options.mode.is_wireframe;

    lights
  }

  /// Prepares the view's own units: the reflections, the nearest depth pyramid, the TLAS, the translucent surfaces in
  /// the `level`'s sight, the scene's stage and the image's.
  pub(super) fn prepare_view(
    &mut self,
    scene: &LevelScene,
    encoder: &mut FrameEncoder,
    frame: &ViewPrepare<'_>,
    level: &LevelPrepare,
  ) {
    xrf_profiler::scope!("prepare view units");

    let has_previous: bool = self.targets.as_ref().is_some_and(ViewTargets::has_previous);

    self
      .features
      .reflections
      .prepare(frame, self.shared.resolve, &self.features.wet, has_previous);
    // Kept while water reflections are enabled even with no water in sight, as their histories are.
    let is_walked: bool =
      self.features.reflections.get_trace().is_some() || self.features.water.get_reflection().is_some();

    self
      .features
      .nearest_depth
      .prepare(frame.device, frame.drawn, is_walked);

    let mut trace_instances: Vec<DrawableTraceInstance<'_>> = Vec::new();

    for kind in DrawableKindSource::list(&self.features.grass, &self.features.movable, scene, frame.passes) {
      kind.list_trace_instances(&mut trace_instances);
    }

    let contents: Option<ViewTlasContents<'_>> = scene.trace.as_ref().map(|trace| ViewTlasContents {
      trace,
      camera: frame.view.position,
      sway_amplitude: self.features.wind.get_sway_amplitude(),
      kinds: &trace_instances,
    });

    self.features.view_tlas.prepare(frame, &mut *encoder, contents.as_ref());
    self
      .features
      .translucency
      .prepare(frame, scene, &mut *encoder, &level.sight);
    self.stages.scene.prepare(frame.options, frame.view);
    self.stages.image.prepare(frame);
  }

  /// Builds the lighting the passes read, with height fog faded out indoors.
  ///
  /// It runs before the scene's units, which ask whether the sun shines this frame.
  pub(super) fn prepare_lighting(
    &mut self,
    frame: &ViewPrepare<'_>,
    lighting_frame: &LightingFrame,
    level: &LevelPrepare,
  ) {
    self.shared.lighting = LightingUniform::new(frame.lighting, frame.view.view, frame.options, lighting_frame);
    self.shared.lighting.height_fog.w *= FogFeature::get_indoor_share(level.camera_hemi);
    self.features.sky.prepare_irradiance(frame, lighting_frame);
  }

  /// Passes the new positions of the rain shadow map and the level's surface to their readers.
  ///
  /// Call it after `commit_time_sliced` moves them, or a frame that redraws one would read it at its previous position.
  pub(super) fn follow_top_down_maps(&mut self) {
    let windows: TopDownWindows = self.get_top_down_windows();

    self.features.rain.follow_cover(windows);
    self.features.wet.follow(windows);
    self.follow_rain_surfaces(windows);
  }

  /// Gives the rain the maps of the level's water and surface that refractive drops land on, while they are drawn.
  fn follow_rain_surfaces(&mut self, windows: TopDownWindows) {
    let is_drawn: bool = self.features.level_surface.is_some() && self.features.is_level_surface_read();

    self.features.rain.follow_surfaces(is_drawn.then_some(windows));
  }

  /// Returns the current positions of the rain shadow map and the level's surface.
  fn get_top_down_windows(&self) -> TopDownWindows {
    let cover: Option<&RainShadowMap> = self.features.rain_shadow_map.as_ref();
    let surface: Option<&LevelSurface> = self.features.level_surface.as_ref();
    let SurfaceWindow {
      window: surface_window,
      shape: surface_shape,
    } = surface.map_or(LevelSurface::get_unmade_window(), LevelSurface::get_window);

    TopDownWindows {
      cover: cover.map_or(RainShadowMap::get_unmade_window(), RainShadowMap::get_window),
      cover_shape: cover.map_or(RainShadowMap::get_unmade_shape(), RainShadowMap::get_shape),
      surface: surface_window,
      surface_shape,
      water: surface.map_or(LevelSurface::get_unmade_water_window(), LevelSurface::get_water_window),
    }
  }

  /// Returns the screen tiles covered by the bounding spheres of visible water, empty when none is in sight.
  fn get_water_tiles(scene: &LevelScene, frame: &ViewPrepare<'_>, level: &LevelPrepare) -> ScreenTiles {
    let mut tiles: ScreenTiles = ScreenTiles::default();

    if level.sight.is_water() {
      let (frustum, view_projection): (CameraFrustum, Mat4) =
        (frame.view.get_frustum(), frame.view.get_view_projection());

      for sphere in scene.statics.list_seen_spheres(&frustum, StaticSight::is_water) {
        tiles.cover_sphere(view_projection, sphere);
      }
    }

    tiles
  }

  /// Returns the screen tiles touched by distortion: the whole screen for water or rain splashes, which have no bounds,
  /// otherwise the tiles of particles and distorting surfaces.
  pub(super) fn get_distortion_tiles(&self, options: &RenderViewOptions) -> ScreenTiles {
    let features: &SceneFeatures = &self.features;

    if options.mode.is_wireframe {
      return ScreenTiles::default();
    }

    if self.is_water_distorting(options) || features.rain.is_distorting() {
      return ScreenTiles::new_whole();
    }

    let mut tiles: ScreenTiles = *features.particles.get_distortion_tiles();

    tiles.cover_tiles(features.translucency.get_distortion_tiles());

    tiles
  }

  /// Returns the screen tiles the translucent surfaces and the particles may touch in a linear scene, and none in a
  /// scene that holds the display values they blend in.
  pub(super) fn get_blended_tiles(&self, options: &RenderViewOptions) -> ScreenTiles {
    if !options.is_scene_linear() {
      return ScreenTiles::default();
    }

    let mut tiles: ScreenTiles = *self.features.particles.get_blended_tiles();

    tiles.cover_tiles(self.features.translucency.get_blended_tiles());

    tiles
  }

  /// Returns whether distortion may blur toward the engine's bloom, which must then be built.
  ///
  /// It may for water, or for a particle or surface whose map has blue or is not loaded yet; splashes of refractive
  /// drops write no blue.
  pub(super) fn is_distortion_blurring(
    &self,
    scene: &LevelScene,
    options: &RenderViewOptions,
    textures: &TextureCache,
  ) -> bool {
    let features: &SceneFeatures = &self.features;

    if options.mode.is_wireframe {
      return false;
    }

    self.is_water_distorting(options)
      || features.particles.is_blurring(textures)
      || (!features.translucency.get_distortion_tiles().is_empty()
        && scene.statics.surfaces.is_distortion_blurring(textures))
  }

  /// Returns whether water draws distortion this frame. Only the engine's does: refractive water refracts by itself, and
  /// flat colour water hides what lies under it.
  fn is_water_distorting(&self, options: &RenderViewOptions) -> bool {
    let water: &RenderWaterSettings = &options.features.water;

    self.features.water.is_drawn()
      && water.is_distorted
      && water.mode == RenderWaterMode::SkyReflection
      && options.mode.is_lit
  }

  /// Prepares the present pass's inputs after every other unit: the `distortion` tiles, the bloom, and the film grain
  /// for `noise_frame`, into `output` at its layout's `scale`.
  pub(super) fn prepare_present(
    &mut self,
    options: &RenderViewOptions,
    (output, scale): (RenderRect, f32),
    noise_frame: u32,
    distortion: ScreenTiles,
  ) {
    if self.targets.is_none() {
      return;
    }

    let features: &SceneFeatures = &self.features;
    let inputs: PresentInputs = PresentInputs {
      is_upscaled: features.resolve.is_rescaled(),
      sharpness: features.resolve.get_present_sharpness(),
      is_occluded: self.stages.lighting.is_occluded(),
      is_indirect: self.stages.lighting.is_indirect(),
      reflection_ratio: features.reflections.get_trace().map(ReflectionTrace::get_ratio),
      distortion,
      selection_color: features.overlays.get_selection_color(),
      marks: features.helpers.get_present_marks(),
      is_engine_bloomed: features.bloom.is_engine_drawn(),
      is_mip_chain_bloomed: features.bloom.is_mip_chain_drawn(),
      is_engine_built: features.bloom.is_engine_built(),
      grass_reach: features.grass.get_cascade_reach(),
      display: self.shared.display,
      grain_frame: noise_frame,
      fade: self.fade,
    };

    self.features.present.prepare(options, (output, scale), inputs);
  }
}
