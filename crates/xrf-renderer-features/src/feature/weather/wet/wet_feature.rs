use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_contract::{RenderRainSettings, WeatherTextureKind};
use xrf_renderer_core::{
  GraphColorAttachment, GraphDeclaration, GraphRuntime, GraphTexture, GraphTextureDescriptor, UniformBinding,
};
use xrf_renderer_scene::{LevelTime, LevelWetness, RainWetness};

use crate::feature::effects::rain::rain_uniform::RainUniform;
use crate::feature::effects::rain::rings::drop_rings::DropRings;
use crate::feature::effects::rain::shadow::rain_shadow_shape::RainShadowShape;
use crate::feature::view::record::shadows_recorded::ShadowsRecorded;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::top_down_windows::TopDownWindows;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::water::refractive::refractive_water_maps::RefractiveWaterMaps;
use crate::feature::weather::wet::draw::wet_apply_parameters::WetApplyParameters;
use crate::feature::weather::wet::draw::wet_draw::WetDraw;
use crate::feature::weather::wet::draw::wet_pass::WetPass;
use crate::feature::weather::wet::draw::wet_patch_parameters::WetPatchParameters;
use crate::feature::weather::wet::wet_clock::WetClock;
use crate::feature::weather::wet::wet_drift::WetDrift;
use crate::feature::weather::wet::wet_stage::WetStage;
use crate::feature::weather::wet::wet_targets::WetTargets;
use crate::feature::weather::wet::wet_uniform::WetUniform;

/// Wet surfaces: wets the G-buffer by the level's wetness and the fill of its puddles (`LevelWetness`), while rain
/// falls and until the level is dry again.
#[derive(Default)]
pub struct WetFeature {
  uniform: WetUniform,
  /// Splash volume and flow from the weather textures, while the surfaces are wet.
  views: Option<[wgpu::TextureView; 2]>,
  /// Drift of the gusts and calm waves, advanced every frame, wet or dry.
  drift: WetDrift,
}

impl WetFeature {
  /// Prepares this frame's wetting from the level's wetness, on `clock` and over the top-down maps at `windows`.
  ///
  /// An orthographic view stays dry, as it has no eye to place the maps around. The drift advances in every case.
  pub fn prepare(
    &mut self,
    &ViewPrepare {
      view,
      options,
      lighting,
      weather,
      weather_textures,
      ..
    }: &ViewPrepare<'_>,
    level: &LevelWetness,
    falling: Option<&RainUniform>,
    clock: WetClock,
    windows: TopDownWindows,
    noise_frame: u32,
  ) {
    self.views = None;

    let density: f32 = falling.map_or(0.0, |_| lighting.rain.map_or(0.0, |rain| rain.density.clamp(0.0, 1.0)));
    let gust: Vec2 = WetUniform::get_gust(lighting.wind);

    self.drift.advance(clock.view, gust, density);

    let has_eye: bool = !view.is_orthographic();

    let settings: RenderRainSettings = options.features.rain;
    let is_puddled: bool = settings.is_puddled();
    let drying: &RainWetness = level.get_wetness();
    let wetness: f32 = drying.get();
    let (fill, storm, soak): (f32, f32, f32) = level.get_puddles();
    // The reflections need the wet gloss as far as the rain reaches, in every rain mode.
    let is_far: bool = options.features.reflections.is_drawn();

    // Only the puddled rain has puddles; the surfaces dry out in every mode.
    if !has_eye
      || !options.mode.is_lit
      || (falling.is_none() && wetness.max(if is_puddled { fill } else { 0.0 }) <= 0.0)
    {
      return;
    }

    let Some(wet) = weather.and_then(|weather| weather.wet.as_ref()) else {
      return;
    };

    let RainShadowShape { texels, reach } = windows.cover_shape;

    self.uniform = WetUniform {
      density,
      time: LevelTime::wrap(clock.splashes, RainUniform::CLOCK_PERIOD),
      gloss_gain: wet.gloss_gain,
      is_puddled: f32::from(u8::from(is_puddled)),
      cover: windows.cover,
      cover_state: Vec4::new(
        texels,
        reach,
        WetUniform::CREEP_MOST * soak,
        WetUniform::get_cover_noise(noise_frame),
      ),
      surface: windows.surface,
      surface_shape: windows.surface_shape,
      water: windows.water,
      puddles: Vec4::new(wetness, settings.puddles, 0.0, settings.ripples),
      puddle_state: Vec4::new(settings.distance, fill, storm, soak),
      reach: Vec4::new(
        f32::from(u8::from(is_far)),
        options.features.reflections.reach,
        wet.distance,
        0.0,
      ),
      drift: self.drift.get(),
      relief: Vec4::new(f32::from(u8::from(settings.is_relief_flooded)), 0.0, 0.0, 0.0),
      drying: Vec4::new(drying.get_peak(), drying.get_left(), 0.0, 0.0),
      rings: Vec4::ZERO,
      rings_aim: Vec4::ZERO,
      patterns: WetUniform::get_patterns(wet),
      darkening: Vec4::new(
        wet.least_albedo,
        // With the light of a traced film the gain would leave soaked ground paler than dry.
        if is_far { 0.0 } else { wetness * wet.albedo_gain },
        0.0,
        0.0,
      ),
    };
    self.views = Some([
      weather_textures
        .get_view(Some(&wet.splash), WeatherTextureKind::Volume)
        .clone(),
      weather_textures
        .get_view(Some(&wet.flow), WeatherTextureKind::Flat)
        .clone(),
    ]);
  }

  /// Takes this frame's rings of the refractive drops.
  pub fn follow_rings(&mut self, rings: DropRings) {
    self.uniform.rings = Vec4::new(rings.tile, rings.reach, rings.strength, 0.0);
    self.uniform.rings_aim = rings.aim.extend(0.0).extend(0.0);
  }

  /// Takes the windows of the top-down maps after they have moved.
  pub fn follow(&mut self, windows: TopDownWindows) {
    let RainShadowShape { texels, reach } = windows.cover_shape;

    self.uniform.cover = windows.cover;
    self.uniform.cover_state.x = texels;
    self.uniform.cover_state.y = reach;
    self.uniform.surface = windows.surface;
    self.uniform.surface_shape = windows.surface_shape;
    self.uniform.water = windows.water;
  }

  /// Returns whether the surfaces are wetted this frame.
  pub fn is_wet(&self) -> bool {
    self.views.is_some()
  }

  /// Returns whether the puddled wetting is drawn this frame, with puddles on the level's surface.
  pub fn is_puddled(&self) -> bool {
    self.is_wet() && self.uniform.is_puddled > 0.5
  }

  /// Returns whether there are puddles this frame, in which no grass is planted.
  pub fn has_puddles(&self) -> bool {
    self.is_puddled() && self.uniform.puddle_state.y > 0.0
  }

  /// Returns the metres from the eye that puddles are drawn to, or none without puddles (`has_puddles`).
  pub(crate) fn get_puddle_distance(&self) -> Option<f32> {
    self.has_puddles().then_some(self.uniform.puddle_state.x)
  }

  /// Returns the reach of the rain shadow map for the reflections' wet gloss, or none when only the engine's reach is
  /// needed.
  pub fn get_reach(&self) -> Option<f32> {
    (self.is_wet() && self.uniform.reach.x > 0.5).then_some(self.uniform.reach.y)
  }

  /// Pushes the uniform of the wet passes and the level surface, while the surfaces are wetted.
  pub fn push_uniform(&self, runtime: &mut GraphRuntime) -> Option<UniformBinding<WetUniform>> {
    self.is_wet().then(|| runtime.push_uniform(&self.uniform))
  }

  /// Adds the wetting of the G-buffer before any light is drawn, and returns its targets for the reflections and the
  /// combine.
  ///
  /// It reads the rain shadow map and the level's surface from the shadows phase, and the refractive drops' `rings`,
  /// which ripple the puddles.
  pub fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes, view, handles, ..
    }: ViewRecord<'a>,
    ShadowsRecorded { covers, wet, surface }: ShadowsRecorded,
    rings: GraphTexture,
  ) -> WetTargets {
    let (Some(covers), Some(wet), Some([splash, flow])) = (covers, wet, &self.views) else {
      return WetTargets {
        surface: handles.nothing,
        reach: handles.nothing,
      };
    };
    let is_puddled: bool = self.uniform.is_puddled > 0.5;
    let maps: &RefractiveWaterMaps = passes.weather.water.get_maps();
    let (width, height) = handles.size;
    let wet_reach: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "wet reach",
      width,
      height,
      WetPass::REACH,
    ));
    let wet_surface: GraphTexture = if is_puddled {
      graph.create_texture(GraphTextureDescriptor::new_2d(
        "wet surface",
        width,
        height,
        WetPass::SURFACE,
      ))
    } else {
      handles.nothing
    };
    let patch: WetPatchParameters<'_> = WetPatchParameters {
      depth_target: handles.depth,
      albedo_target: handles.albedo,
      normal_target: handles.normal,
      material_target: handles.material,
      relief_target: handles.relief,
      cover: covers.depth,
      cover_pyramid: covers.pyramid,
      slanted_rain: surface.slanted_rain,
      surface_lowest: surface.lowest,
      puddles: surface.puddles,
      surface_water: surface.water,
      splash: bindings.import_view(&mut *graph, "wet splash", splash),
      flow: bindings.import_view(&mut *graph, "wet flow", flow),
      ripples: bindings.import_view(&mut *graph, "wet ripples", &maps.ripples),
      puddle_noise: bindings.import_view(&mut *graph, "puddle noise", &maps.perlin),
      puddle_normal: bindings.import_view(&mut *graph, "puddle normal", &maps.normal),
      rain_rings: rings,
      wet_sampler: passes.weather.wet.get_sampler(),
      wet,
    };
    let apply: WetApplyParameters = WetApplyParameters {
      depth_target: handles.depth,
      material_target: handles.material,
      patched: handles.light,
      wet_surface,
      wet,
    };

    // The patches go into the light target, with the puddled patch's wet surface beside it. The apply stage then reads
    // both.
    let builder = graph
      .add_raster_pass("wet patch")
      .parameters(&patch)
      .color(GraphColorAttachment::new(handles.light, wgpu::LoadOp::Load));
    let builder = if is_puddled {
      builder.color(GraphColorAttachment::new(
        wet_surface,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
    } else {
      builder
    };

    builder
      .color(GraphColorAttachment::new(
        wet_reach,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .record(move |context| {
        let draw: WetDraw = WetDraw {
          stage: WetStage::Patch,
          is_puddled,
        };

        passes.weather.wet.record(context, draw, view, &patch);
      });

    graph
      .add_raster_pass("wet apply")
      .parameters(&apply)
      .color(GraphColorAttachment::new(handles.normal, wgpu::LoadOp::Load))
      .color(GraphColorAttachment::new(handles.albedo, wgpu::LoadOp::Load))
      .record(move |context| {
        let draw: WetDraw = WetDraw {
          stage: WetStage::Apply,
          is_puddled,
        };

        passes.weather.wet.record(context, draw, view, &apply);
      });

    WetTargets {
      surface: wet_surface,
      reach: wet_reach,
    }
  }
}

impl ViewFeature for WetFeature {
  /// Resets the drift after a motion restart. A cut keeps it, as the drift follows the time and not the camera.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Motion {
      self.drift = WetDrift::default();
    }
  }
}
