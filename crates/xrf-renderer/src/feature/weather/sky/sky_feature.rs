use xrf_math::glam::Vec4;
use xrf_renderer_contract::{
  RenderAppliedReport, RenderLightLevel, RenderReflectionProbeResolution, RenderSky, WeatherTextureKind,
};
use xrf_renderer_core::{FrameGraph, GraphColorAttachment, GraphDeclaration, StorageValue};

use crate::feature::effects::flares::sun_sprite::SunSprite;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_frame::ViewFrame;
use crate::feature::view::view_frame_end::ViewFrameEnd;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::weather::sky::deband::sky_deband::SkyDeband;
use crate::feature::weather::sky::dome::sky_haze_parameters::SkyHazeParameters;
use crate::feature::weather::sky::dome::sky_motion_parameters::SkyMotionParameters;
use crate::feature::weather::sky::irradiance::sky_harmonics::SkyHarmonics;
use crate::feature::weather::sky::irradiance::sky_irradiance::SkyIrradiance;
use crate::feature::weather::sky::prefilter::sky_prefilter::SkyPrefilter;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::feature::weather::sky::sky_views::SkyViews;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::lighting::unit::daylight::Daylight;
use crate::lighting::unit::light_units::LightUnits;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_time::LevelTime;

/// The sky a view draws and reflects: its textures as the weather holds them this frame, with the sun's sprite, the
/// prefiltered cube the reflections and the screen-space specular read, filled again as the frame's scheduler grants it
/// (`SkyRefill`), the haze map the distance fades into, and under linear lighting the sky's irradiance.
#[derive(Default)]
pub(crate) struct SkyFeature {
  views: Option<SkyViews>,
  /// The sun's sprite as the sky draws it, where one is drawn.
  sun_sprite: Option<SunSprite>,
  /// The sky's textures smoothed where they band, which the combine draws the sky with while the debanding smooths.
  deband: Option<SkyDeband>,
  /// The prefiltered cube, while the screen-space reflections and specular read it.
  prefilter: Option<SkyPrefilter>,
  /// What the sky group binds in the prefiltered cube's place while none is kept: the weather's placeholder cube.
  unfiltered: Option<wgpu::TextureView>,
  /// Whether the haze map is drawn this frame.
  is_hazing: bool,
  /// The sky's irradiance, while the lighting is linear.
  irradiance: Option<SkyIrradiance>,
  /// The harmonics this frame lights the hemisphere by: the last the irradiance read back, none under the engine's
  /// light.
  harmonics: SkyHarmonics,
}

impl SkyFeature {
  /// The clouds' two layers' drift a second, `xy` the first's and `zw` the second's: the ways `setHP(PI_DIV_4, 0)` and
  /// `setHP(PI_DIV_4 + PI_DIV_8, 0)` as `RenderClouds` packs them into bytes, times `CLOUD_SPEED0` and `CLOUD_SPEED1`
  /// (`shared/cloudconfig.h`), on `timers.z`, which runs a tenth as fast.
  const CLOUD_DRIFT: [f64; 4] = [
    -0.709_803_9 * 0.1 * 0.1,
    0.701_960_8 * 0.1 * 0.1,
    -0.929_411_8 * 0.05 * 0.1,
    0.380_392_2 * 0.05 * 0.1,
  ];

  /// How far the clouds' layers have drifted at `time`, wrapped within the textures' repeat, the first in `xy` and the
  /// second in `zw`.
  pub(crate) fn get_cloud_drift(time: LevelTime) -> Vec4 {
    Vec4::from_array(Self::CLOUD_DRIFT.map(|rate| time.get_turns(rate)))
  }

  /// Takes this frame's sky: its textures and the sun's sprite (`sun_sprite`) as the weather textures hold them, the
  /// level's environment cubes beside them, and the prefiltered cube at the size the settings ask, made again where
  /// that changed.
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
        .get_or_insert_with(SkyDeband::default)
        .prepare(device, weather_textures, sky, options);
    } else {
      self.deband = None;
    }

    // Linear lighting lights the hemisphere by the sky's irradiance; the engine's by its cubes.
    if options.is_light_linear() {
      self.harmonics = self
        .irradiance
        .get_or_insert_with(|| SkyIrradiance::new(device))
        .take_harmonics();
    } else {
      self.irradiance = None;
      self.harmonics = SkyHarmonics::default();
    }

    // The prefiltered cube is the screen-space reflections' and specular's alone.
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

  /// Offers `scheduler` a refill of the prefiltered cube, while one is kept (`SkyRefill::offer`), the reflection probe
  /// filling its first mip where `is_probed`.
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

  /// Takes the parts of the refill `scheduler` granted (`SkyRefill::commit`).
  pub(crate) fn commit_refill(&mut self, scheduler: &TimeSliceScheduler) {
    if let Some(prefilter) = &mut self.prefilter {
      prefilter.refill.commit(scheduler);
    }
  }

  /// Writes into `applied` whether the sky is drawn with its textures smoothed where they band.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport) {
    applied.is_sky_debanded = self.deband.is_some();
  }

  /// The sun's sprite as the sky draws it, where one is drawn.
  pub(crate) fn get_sun_sprite(&self) -> Option<&SunSprite> {
    self.sun_sprite.as_ref()
  }

  /// Writes the sky's motion where nothing was drawn, which the resolves carry its history by.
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

  /// What the lighting draws the sky with this frame. A keyframe whose textures are not all up is blended out, so a
  /// sky still loading shows the other one.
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
      light_units: LightUnits::of(options, lighting, &self.harmonics, daylight.as_ref()),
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
      sky_harmonics: self.harmonics,
      sun_sprite: self
        .get_sun_sprite()
        .filter(|sprite| weather_textures.is_up(&sprite.texture))
        .map_or(Vec4::ZERO, |sprite| sprite.look),
    }
  }

  /// The sky's textures this frame, once prepared.
  pub(crate) fn get_views(&self) -> Option<&SkyViews> {
    self.views.as_ref()
  }

  /// Whether the haze map is drawn this frame.
  pub(crate) fn is_hazing(&self) -> bool {
    self.is_hazing && self.views.is_some()
  }

  /// Adds the sky: its textures and the prefiltered cube imported, the reflection probe's face drawn into its first mip
  /// where `reflection_probe` draws one, the cube filled where this frame refills it, and the haze map drawn; answers
  /// the sky's parameters, which the combine, the water and the translucent surfaces bind, none before it is prepared.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    reflection_probe: Option<&'a ReflectionProbeCube>,
  ) -> Option<SkyParameters<'a>> {
    let ViewRecord {
      passes, handles, lit, ..
    } = record;
    let views: &'a SkyViews = self.views.as_ref()?;
    let cube: &'a wgpu::TextureView = match (&self.prefilter, &self.unfiltered) {
      (Some(prefilter), _) => &prefilter.cube,
      (None, Some(unfiltered)) => unfiltered,
      (None, None) => return None,
    };
    let sky: SkyParameters<'_> = passes.sky.import(views, cube, &mut *graph, &mut *bindings);

    if let Some(irradiance) = &self.irradiance {
      irradiance.add_passes(GraphDeclaration::new(graph, bindings, runtime), passes, &sky, &lit);
    }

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

    Some(sky)
  }

  /// The sky's parameters as the combine draws it: `sky`, with the smoothed debanding's smoothed copies in place of its
  /// textures (`SkyDeband::add_passes`).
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
  /// Asks for the harmonics this frame copied out.
  fn end_frame(&mut self, _end: &mut ViewFrameEnd<'_>) {
    if let Some(irradiance) = &self.irradiance {
      irradiance.request();
    }
  }

  /// Forgets what the frame drew: the prefiltered cube's refill, the harmonics it copied out and the smoothed textures.
  fn abandon_frame(&mut self) {
    if let Some(prefilter) = &mut self.prefilter {
      prefilter.refill.abandon_frame();
    }

    if let Some(irradiance) = &self.irradiance {
      irradiance.abandon();
    }

    if let Some(deband) = &mut self.deband {
      deband.abandon_frame();
    }
  }
}
