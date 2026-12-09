use std::ops::Range;

use xrf_math::glam::Vec4;
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphColorAttachment, GraphDeclaration, GraphTexture, StorageValue, UniformBinding,
};

use crate::contract::feature::lighting::model::render_light_level::RenderLightLevel;
use crate::contract::feature::tracing::render_reflection_probe_resolution::RenderReflectionProbeResolution;
use crate::contract::report::applied::render_applied_report::RenderAppliedReport;
use crate::feature::effects::flares::sun_sprite::SunSprite;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::sky::deband::sky_deband::SkyDeband;
use crate::feature::weather::sky::dome::sky_haze_parameters::SkyHazeParameters;
use crate::feature::weather::sky::dome::sky_motion_parameters::SkyMotionParameters;
use crate::feature::weather::sky::irradiance::sky_harmonics::SkyHarmonics;
use crate::feature::weather::sky::irradiance::sky_irradiance::SkyIrradiance;
use crate::feature::weather::sky::prefilter::sky_prefilter::SkyPrefilter;
use crate::feature::weather::sky::prefilter::sky_prefilter_parameters::SkyPrefilterParameters;
use crate::feature::weather::sky::prefilter::sky_prefilter_pass::SkyPrefilterPass;
use crate::feature::weather::sky::prefilter::sky_prefilter_uniform::SkyPrefilterUniform;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::feature::weather::sky::sky_views::SkyViews;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::lighting::unit::daylight::Daylight;
use crate::lighting::unit::light_units::LightUnits;
use crate::lighting::weather::render_sky::RenderSky;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::level::view::view_frame::ViewFrame;
use crate::scene::level::view::view_prepare::ViewPrepare;
use crate::scene::texture::weather_texture_kind::WeatherTextureKind;

/// The sky a view draws and reflects: its textures as the weather holds them this frame, with the sun's sprite, the
/// prefiltered cube the reflections and the screen-space specular read, filled again as the frame's scheduler grants it
/// (at once when new; in parts, one a frame, while the reflection probe fills its first mip; else whole after
/// `REFILL_WAIT_LEAST` frames and within `REFILL_WAIT_MOST` more, as the sky and its light move slowly), the haze map
/// the distance fades into, and under linear lighting the sky's irradiance.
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
  /// Whether the prefiltered cube was filled since it was made.
  is_filled: bool,
  /// The refill offered this frame and its parts offered; the parts this frame fills, its first and how many; the
  /// refill under way, whether cut in parts (the probe filling the first mip) and its parts filled; frames since a
  /// grant of all the parts offered; and frames since the last refill ended before the next is offered.
  refill: Option<(TimeSliceTicket, u32)>,
  refilled: Option<(u32, u32)>,
  is_parted: bool,
  parts_filled: u32,
  waited: u32,
  rested: u32,
}

impl SkyFeature {
  /// Frames a filled cube waits before a refill whole is offered, so spare budget does not refill a slow sky every
  /// frame.
  const REFILL_WAIT_LEAST: u32 = 4;
  /// Parts of a refill in parts offered a frame: its cost spread over the frames a refill whole rested and waited,
  /// rather than landing on one of them.
  const REFILL_PACE: u32 = 1;
  /// Frames an offered refill of the prefiltered cube waits at most.
  const REFILL_WAIT_MOST: u32 = 4;
  /// Milliseconds a refill costs before the timer measured one.
  const REFILL_SEED: f32 = 0.2;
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
      self.deband.get_or_insert_with(SkyDeband::default).prepare(
        device,
        weather_textures,
        sky,
        options.show.is_clouded,
      );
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
    self.refill = None;
    self.refilled = None;

    if !options.features.reflections.is_drawn() {
      self.prefilter = None;
      self.empty_prefilter();
      self.unfiltered = Some(weather_textures.get_view(None, WeatherTextureKind::Cube).clone());

      return;
    }

    let probe: RenderReflectionProbeResolution = options.features.reflections.probe;

    if self.prefilter.as_ref().is_some_and(|it| it.probe != probe) {
      self.prefilter = None;
      self.empty_prefilter();
    }

    self.prefilter.get_or_insert_with(|| SkyPrefilter::new(device, probe));
    self.unfiltered = None;
  }

  /// Offers `scheduler` a refill of the prefiltered cube, while one is kept: whole at once when it was never filled.
  /// Where the reflection probe fills the first mip (`is_probed`) a refill is cut in `SkyPrefilter::REFILL_PARTS`,
  /// offered `REFILL_PACE` a frame, one refill after another; else drawn whole after its rest. A refill begun the other
  /// way starts again.
  pub(crate) fn offer_refill(&mut self, scheduler: &mut TimeSliceScheduler, is_probed: bool) {
    if self.prefilter.is_none() {
      return;
    }

    if self.is_parted != is_probed {
      self.is_parted = is_probed;
      self.parts_filled = 0;
    }

    if self.is_filled && !self.is_parted && self.rested < Self::REFILL_WAIT_LEAST {
      self.rested += 1;

      return;
    }

    let parts: u32 = self.get_refill_parts();
    let left: u32 = parts - self.parts_filled;
    let (job, offered): (TimeSliceJob, u32) = if self.is_filled && self.is_parted {
      // A part a frame whatever the budget: waiting, the probe's bands, nearer their deadline, took the budget first
      // and held a refill to a part every few frames.
      let offered: u32 = Self::REFILL_PACE.min(left);
      let units: f32 = offered as f32 / parts as f32;

      (
        TimeSliceJob::new_now(&SkyPrefilterPass::PASSES, Self::REFILL_SEED, units),
        offered,
      )
    } else if self.is_filled {
      let job: TimeSliceJob = TimeSliceJob::new_waiting(
        &SkyPrefilterPass::PASSES,
        Self::REFILL_SEED,
        1.0,
        self.waited,
        Self::REFILL_WAIT_MOST,
      );

      (job, left)
    } else {
      (
        TimeSliceJob::new_now(&SkyPrefilterPass::PASSES, Self::REFILL_SEED, 1.0),
        left,
      )
    };

    // The parts offered past their wait draw at once, as a refill whole did.
    self.refill = Some((scheduler.offer(job.in_parts(offered, offered)), offered));
  }

  /// Takes the parts of the refill `scheduler` granted: a refill granted fewer parts than it offered waits a frame more,
  /// and one granted its last part rests.
  pub(crate) fn commit_refill(&mut self, scheduler: &TimeSliceScheduler) {
    let Some((ticket, offered)) = self.refill.take() else {
      return;
    };
    let granted: u32 = scheduler.get_granted_parts(ticket);

    self.waited = if granted >= offered { 0 } else { self.waited + 1 };

    if granted == 0 {
      return;
    }

    self.refilled = Some((self.parts_filled, granted));
    self.parts_filled += granted;

    if self.parts_filled >= self.get_refill_parts() {
      self.is_filled = true;
      self.parts_filled = 0;
      self.rested = 0;
    }
  }

  /// The parts a refill is cut in: `SkyPrefilter::REFILL_PARTS` where the reflection probe fills the first mip, else
  /// one.
  fn get_refill_parts(&self) -> u32 {
    if self.is_parted { SkyPrefilter::REFILL_PARTS } else { 1 }
  }

  /// Forgets that the prefiltered cube holds anything: it fills whole at once when next kept.
  fn empty_prefilter(&mut self) {
    self.is_filled = false;
    self.parts_filled = 0;
  }

  /// Forgets a refill this frame drew to, where its frame was not submitted: it fills whole again at once; and drops
  /// the harmonics that frame copied out.
  pub(crate) fn abandon_frame(&mut self) {
    if self.refilled.is_some() {
      self.empty_prefilter();
    }

    if let Some(irradiance) = &self.irradiance {
      irradiance.abandon();
    }

    if let Some(deband) = &mut self.deband {
      deband.abandon_frame();
    }
  }

  /// Asks for the harmonics copied out with the frame just submitted.
  pub(crate) fn request_readback(&self) {
    if let Some(irradiance) = &self.irradiance {
      irradiance.request();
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
      self.add_prefilter_passes(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        &sky,
        prefilter,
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

  /// Adds the passes filling the prefiltered sky cube this frame, a mip each: the first the reflection probe's face
  /// drawn this frame, the level around the camera lit with the sky behind, or the sky's cubes alone as the sky is
  /// drawn where none is; each after it from the mips before it over its roughness's lobe.
  fn add_prefilter_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    sky: &SkyParameters<'a>,
    prefilter: &'a SkyPrefilter,
    reflection_probe: Option<&'a ReflectionProbeCube>,
  ) {
    let ViewRecord { passes, lit, .. } = record;
    let (lighting, exposure): (UniformBinding<LightingUniform>, GraphBuffer) = (lit.lighting, lit.exposure);
    let empty: GraphTexture = bindings.import_view(
      &mut *graph,
      "sky prefilter none",
      passes.weather.sky_prefilter.get_empty(),
    );

    for (index, level) in prefilter.levels.iter().enumerate() {
      let source: GraphTexture = level.source.as_ref().map_or(empty, |before| {
        bindings.import_view(&mut *graph, "sky prefilter before", before)
      });
      let faces: GraphTexture = bindings.import_view(&mut *graph, "sky prefilter level", &level.target);

      if let (0, Some(cube)) = (index, reflection_probe) {
        cube.add_passes(GraphDeclaration::new(graph, bindings, runtime), record, sky, faces);

        continue;
      }

      let Some(refilled) = self.refilled else {
        continue;
      };
      let faces_filled: Range<u32> = SkyPrefilter::get_refill_faces(index, refilled, self.is_parted);

      if faces_filled.is_empty() {
        continue;
      }

      let settings: UniformBinding<SkyPrefilterUniform> = runtime.push_uniform(&SkyPrefilterUniform::new(
        index as u32,
        prefilter.levels.len() as u32,
        level.size,
        prefilter.probe.get_size(),
        SkyPrefilterPass::SAMPLES,
        faces_filled.start,
      ));
      let parameters: SkyPrefilterParameters<'_> = SkyPrefilterParameters {
        sky_cube_0: sky.sky_cube_0,
        sky_cube_1: sky.sky_cube_1,
        sky_clouds_0: sky.sky_clouds_0,
        sky_clouds_1: sky.sky_clouds_1,
        sky_clamp: sky.sky_clamp,
        sky_repeat: sky.sky_repeat,
        source,
        lighting,
        exposure: StorageValue::new(exposure),
        settings,
        faces,
      };
      let (size, face_count): (u32, u32) = (level.size, faces_filled.len() as u32);

      graph
        .add_compute_pass(SkyPrefilterPass::PASSES[index])
        .parameters(&parameters)
        .record(move |context| {
          passes
            .weather
            .sky_prefilter
            .record(context, size, face_count, &parameters);
        });
    }
  }
}

impl ViewFeature for SkyFeature {
  fn release(&mut self) {
    self.prefilter = None;
    self.irradiance = None;
    self.deband = None;
  }
}
