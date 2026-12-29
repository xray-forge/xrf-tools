use xrf_math::glam::Vec4;
use xrf_renderer_contract::{
  RenderAppliedReport, RenderLightLevel, RenderReflectionProbeResolution, RenderSky, WeatherTextureKind,
};
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphColorAttachment, GraphDeclaration, StorageValue, UniformBinding,
};

use crate::feature::effects::flares::sun_sprite::SunSprite;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;
use crate::feature::view::frame_lighting::lighting_frame::LightingFrame;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_frame::ViewFrame;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::sky::deband::sky_deband::SkyDeband;
use crate::feature::weather::sky::dome::sky_haze_parameters::SkyHazeParameters;
use crate::feature::weather::sky::dome::sky_motion_parameters::SkyMotionParameters;
use crate::feature::weather::sky::irradiance::sky_irradiance::SkyIrradiance;
use crate::feature::weather::sky::irradiance::sky_level_uniform::SkyLevelUniform;
use crate::feature::weather::sky::prefilter::sky_prefilter::SkyPrefilter;
use crate::feature::weather::sky::prefilter::sky_refill::SkyRefill;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::feature::weather::sky::sky_views::SkyViews;
use crate::frame::level_time::LevelTime;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::lighting::unit::daylight::Daylight;
use crate::lighting::unit::light_units::LightUnits;
use crate::pass::view::view_binding::ViewBinding;

/// Sky of a view, drawn and reflected.
///
/// It holds the weather's textures of this frame, the sun's sprite, the prefiltered cube of the reflections and the
/// screen-space specular (refilled by `SkyRefill`), and under linear lighting the sky's irradiance. It also draws the
/// haze map.
#[derive(Default)]
pub(crate) struct SkyFeature {
  views: Option<SkyViews>,
  /// Sun's sprite, when one is drawn.
  sun_sprite: Option<SunSprite>,
  /// Smoothed copies of the sky's textures for the combine, while the debanding smooths.
  deband: Option<SkyDeband>,
  /// Prefiltered cube, while the screen-space reflections and specular read it.
  prefilter: Option<SkyPrefilter>,
  /// Weather's placeholder cube, bound while there is no prefiltered cube.
  unfiltered: Option<wgpu::TextureView>,
  /// Whether the haze map is drawn this frame.
  is_hazing: bool,
  /// Sky's irradiance, while the lighting is linear.
  irradiance: Option<SkyIrradiance>,
}

impl SkyFeature {
  /// Drift a second of the two cloud layers, the first in `xy` and the second in `zw`.
  ///
  /// The directions are `setHP(PI_DIV_4, 0)` and `setHP(PI_DIV_4 + PI_DIV_8, 0)` as `RenderClouds` packs them into
  /// bytes, times `CLOUD_SPEED0` and `CLOUD_SPEED1` (`shared/cloudconfig.h`), on `timers.z`, which runs at a tenth of
  /// real time.
  const CLOUD_DRIFT: [f64; 4] = [
    -0.709_803_9 * 0.1 * 0.1,
    0.701_960_8 * 0.1 * 0.1,
    -0.929_411_8 * 0.05 * 0.1,
    0.380_392_2 * 0.05 * 0.1,
  ];

  /// Takes over the prefiltered cube of `last`, which counts as empty, and its debanded textures, which hold for as
  /// long as their pictures are the sky's.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.deband = last.deband;
    self.prefilter = last.prefilter.map(|prefilter| SkyPrefilter {
      refill: SkyRefill::default(),
      ..prefilter
    });
  }

  /// Returns the drift of the cloud layers at `time`, wrapped to the textures' repeat, the first in `xy` and the second
  /// in `zw`.
  pub(crate) fn get_cloud_drift(time: LevelTime) -> Vec4 {
    Vec4::from_array(Self::CLOUD_DRIFT.map(|rate| time.get_turns(rate)))
  }

  /// Prepares this frame's sky: its textures, the sun's sprite, the level's environment cubes and the prefiltered cube,
  /// which is recreated when its size setting changes.
  pub(crate) fn prepare(
    &mut self,
    &ViewPrepare {
      device,
      passes,
      options,
      lighting,
      weather_textures,
      ..
    }: &ViewPrepare<'_>,
    sun_sprite: Option<SunSprite>,
    environments: &[String],
  ) {
    let sky: &RenderSky = &lighting.sky;
    self.views = Some(passes.sky.collect(
      weather_textures,
      sky,
      sun_sprite.as_ref().map(|sprite| sprite.texture.as_str()),
      environments,
    ));
    self.sun_sprite = sun_sprite;
    self.is_hazing = options.mode.is_lit && options.show.is_sky_visible && options.show.is_sky_hazed;

    if SkyDeband::is_asked(options) {
      self
        .deband
        .get_or_insert_with(SkyDeband::new)
        .prepare(device, weather_textures, sky, options);
    } else {
      self.deband = None;
    }

    // Only the screen-space reflections and specular read the prefiltered cube.
    if !options.features.reflections.is_drawn() {
      self.prefilter = None;
      self.unfiltered = Some(weather_textures.get_view(None, WeatherTextureKind::Cube).clone());

      return;
    }

    let probe: RenderReflectionProbeResolution = options.features.reflections.probe;

    self.prefilter.take_if(|it| it.probe != probe);
    self
      .prefilter
      .get_or_insert_with(|| SkyPrefilter::new(device, probe))
      .refill
      .begin_frame();
    self.unfiltered = None;
  }

  /// Prepares the levels of the sky's irradiance from this frame's `lighting_frame`.
  ///
  /// Only linear lighting uses them; the engine's lighting takes the hemisphere from the weather's cubes.
  pub(crate) fn prepare_irradiance(
    &mut self,
    &ViewPrepare {
      device,
      options,
      lighting,
      ..
    }: &ViewPrepare<'_>,
    lighting_frame: &LightingFrame,
  ) {
    if !options.is_light_linear() {
      self.irradiance = None;

      return;
    }

    self
      .irradiance
      .get_or_insert_with(|| SkyIrradiance::new(device))
      .prepare(SkyLevelUniform::new(options, lighting, lighting_frame));
  }

  /// Offers `scheduler` a refill of the prefiltered cube (`SkyRefill::offer`); with `is_probed` the reflection probe
  /// fills the first mip.
  pub(crate) fn offer_refill(
    &mut self,
    scheduler: &mut TimeSliceScheduler,
    is_probed: bool,
    is_probe_completing: bool,
  ) {
    if let Some(prefilter) = &mut self.prefilter {
      prefilter.refill.offer(scheduler, is_probed, is_probe_completing);
    }
  }

  /// Takes the refill parts that `scheduler` granted (`SkyRefill::commit`).
  pub(crate) fn commit_refill(&mut self, scheduler: &TimeSliceScheduler) {
    if let Some(prefilter) = &mut self.prefilter {
      prefilter.refill.commit(scheduler);
    }
  }

  /// Writes into `applied` whether the sky is drawn from debanded textures.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport) {
    applied.is_sky_debanded = self.deband.is_some();
  }

  /// Returns the sun's sprite, when one is drawn.
  pub(crate) fn get_sun_sprite(&self) -> Option<&SunSprite> {
    self.sun_sprite.as_ref()
  }

  /// Adds the pass that writes the sky's motion where nothing was drawn, by which the resolves reproject the sky.
  pub(crate) fn add_motion_pass<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    passes: LevelPasses<'a>,
    view: &'a ViewBinding,
    handles: ViewTargetHandles,
  ) {
    let sky_motion: SkyMotionParameters = SkyMotionParameters {
      depth_target: handles.depth,
    };

    graph
      .add_raster_pass("sky motion")
      .parameters(&sky_motion)
      .color(GraphColorAttachment::new(handles.motion, wgpu::LoadOp::Load))
      .record(move |context| passes.weather.sky_motion.record(context, view, &sky_motion));
  }

  /// Returns the sky's part of this frame's lighting.
  ///
  /// A keyframe whose textures are not all loaded is blended out, so the other keyframe shows meanwhile.
  pub(crate) fn get_lighting_frame(
    &self,
    &ViewPrepare {
      options,
      lighting,
      weather_textures,
      ..
    }: &ViewPrepare<'_>,
    shared: &ViewFrame,
    time: LevelTime,
  ) -> LightingFrame {
    let sky: &RenderSky = &lighting.sky;
    let daylight: Option<Daylight> = (options.is_light_linear()
      && options.features.light_level == RenderLightLevel::Physical)
      .then(|| Daylight::of(lighting, options.features.sun_tint));
    let side = |index: usize| {
      let clouds: Option<&str> = sky.clouds.textures[index]
        .as_deref()
        .filter(|_| options.show.is_clouded);

      weather_textures.is_settled(sky.textures[index].as_deref())
        && weather_textures.is_settled(sky.environments[index].as_deref())
        && weather_textures.is_settled(clouds)
    };

    LightingFrame {
      exposure: shared.exposure,
      display: shared.display,
      light_units: LightUnits::of(options, lighting),
      daylight,
      sky_blend: match (side(0), side(1)) {
        (true, false) => 0.0,
        (false, true) => 1.0,
        _ => sky.blend,
      },
      is_irradiance_up: sky
        .environments
        .iter()
        .all(|reference| reference.as_deref().is_some_and(|it| weather_textures.is_up(it))),
      cloud_drift: Self::get_cloud_drift(time),
      sun_sprite: self
        .get_sun_sprite()
        .filter(|sprite| weather_textures.is_up(&sprite.texture))
        .map_or(Vec4::ZERO, |sprite| sprite.look),
    }
  }

  /// Returns the sky's textures of this frame, or none before the sky is prepared.
  pub(crate) fn get_views(&self) -> Option<&SkyViews> {
    self.views.as_ref()
  }

  /// Returns whether the haze map is drawn this frame.
  pub(crate) fn is_hazing(&self) -> bool {
    self.is_hazing && self.views.is_some()
  }

  /// Imports the sky's textures and the prefiltered cube as the parameters of the passes that draw or reflect the sky.
  /// Returns none before the sky is prepared.
  pub(crate) fn import<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
    passes: LevelPasses<'a>,
  ) -> Option<SkyParameters<'a>> {
    let prefiltered: &'a wgpu::TextureView = match &self.prefilter {
      Some(prefilter) => &prefilter.cube,
      None => self.unfiltered.as_ref()?,
    };

    Some(passes.sky.import(self.views.as_ref()?, prefiltered, graph, bindings))
  }

  /// Adds the projection of the sky's irradiance and returns the levelled lighting (`SkyIrradiance::add_pass`), which
  /// every later pass binds. Under the engine's lighting it returns the view's own.
  pub(crate) fn add_irradiance_pass<'a>(
    &'a self,
    declaration: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) -> UniformBinding<LightingUniform> {
    match (&self.irradiance, record.sky) {
      (Some(irradiance), Some(sky)) => irradiance.add_pass(declaration, record, sky),
      _ => record.lit.lighting,
    }
  }

  /// Adds the sky's passes: the reflection probe's face, the refill of the prefiltered cube and the haze map, each
  /// where due.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    reflection_probe: Option<&'a ReflectionProbeCube>,
  ) {
    let ViewRecord {
      passes, handles, lit, ..
    } = record;
    let Some(sky) = record.sky else {
      return;
    };

    if let Some(prefilter) = &self.prefilter {
      prefilter.add_passes(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        &sky,
        reflection_probe,
      );
    }

    if self.is_hazing {
      let parameters: SkyHazeParameters = SkyHazeParameters {
        lighting: lit.lighting,
        exposure: StorageValue::new(lit.exposure),
      };

      graph
        .add_raster_pass("haze")
        .parameters(&parameters)
        .parameters(&sky)
        .color(GraphColorAttachment::new(
          handles.haze,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .record(move |context| passes.weather.sky_haze.record(context, &parameters, &sky));
    }
  }

  /// Returns the sky's parameters for the combine: `sky`, with the debanded copies in place of its textures
  /// (`SkyDeband::add_passes`).
  pub(crate) fn add_drawn_sky<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    sky: SkyParameters<'a>,
  ) -> SkyParameters<'a> {
    match &self.deband {
      Some(deband) => deband.add_passes(graph, bindings, passes, sky),
      None => sky,
    }
  }
}

impl ViewFeature for SkyFeature {
  /// Refills the prefiltered cube whole after a cut of the lighting, as it holds the old sky.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Light
      && let Some(prefilter) = &mut self.prefilter
    {
      prefilter.refill.forget();
    }
  }

  /// Drops what the unsubmitted frame drew: the refill of the prefiltered cube and the debanded textures.
  fn abandon_frame(&mut self) {
    if let Some(prefilter) = &mut self.prefilter {
      prefilter.refill.abandon_frame();
    }

    if let Some(deband) = &mut self.deband {
      deband.abandon_frame();
    }
  }
}
