use std::sync::Arc;
use std::time::Instant;

use xrf_renderer_contract::{
  RenderAppliedReport, RenderAssetSource, RenderLevelWeather, RenderLighting, RenderMeterReading,
};
use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::feature::effects::flares::flares_feature::FlaresFeature;
use crate::feature::effects::flares::sun_sprite::SunSprite;
use crate::feature::effects::thunder::thunder_feature::ThunderFeature;
use crate::feature::image::meter::meter_feature::MeterFeature;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::view::view_units::view_units;
use crate::feature::weather::fog::fog_feature::FogFeature;
use crate::feature::weather::sun_shafts::sun_shafts_feature::SunShaftsFeature;
use crate::feature::weather::volumetric::shaft_inputs::ShaftInputs;
use crate::feature::weather::volumetric::volumetric_feature::VolumetricFeature;
use crate::feature::weather::volumetric::volumetric_shafts::VolumetricShafts;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::scene::level::level_prepare::LevelPrepare;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;

/// Units laid over a view's lit frame before the resolve: the volumetric lights and the sun shafts, the thunder's
/// strike, the lens flares, the scattering fog, and the spot meter that reads the result.
///
/// The translucent surfaces, the particles, the rain and the engine's bloom are recorded between them.
pub(crate) struct EffectStage {
  volumetric: VolumetricFeature,
  sun_shafts: SunShaftsFeature,
  thunder: ThunderFeature,
  flares: FlaresFeature,
  fog: FogFeature,
  meter: MeterFeature,
}

impl EffectStage {
  /// Creates the stage with nothing drawn yet.
  pub(crate) fn new() -> Self {
    Self {
      volumetric: VolumetricFeature::default(),
      sun_shafts: SunShaftsFeature::default(),
      thunder: ThunderFeature::default(),
      flares: FlaresFeature::new(),
      fog: FogFeature::default(),
      meter: MeterFeature::default(),
    }
  }

  /// Takes over the froxels' textures of `last`.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.volumetric.reuse_resources(last.volumetric);
  }

  /// Requests the textures of the lens flares the `weather` shows now and fades to.
  pub(crate) fn request_textures(
    &self,
    lighting: &RenderLighting,
    weather: Option<&Arc<RenderLevelWeather>>,
    weather_textures: &mut WeatherTextureCache,
    assets: &Arc<dyn RenderAssetSource>,
  ) {
    self.flares.request(lighting, weather, weather_textures, assets);
  }

  /// Prepares this frame's units at the view's clock `now` and from what the `level` provides. Returns the sun's sprite
  /// for the sky, or `None` where no sprite is drawn.
  pub(crate) fn prepare(&mut self, frame: &ViewPrepare<'_>, level: &LevelPrepare, now: Instant) -> Option<SunSprite> {
    let (device, options, lighting) = (frame.device, frame.options, frame.lighting);
    let sun_sprite: Option<SunSprite> = self.flares.prepare(frame, now);

    self.thunder.prepare(frame);
    self.sun_shafts.prepare(options, lighting);
    self
      .fog
      .prepare(options, lighting, Some(frame.drawn), level.time.now, level.camera_hemi);
    self.volumetric.prepare(device, options);
    self.meter.prepare(device, options);

    sun_sprite
  }

  /// Writes into `applied` what it draws this frame: the height fog, and the lens flare where the sky draws the sun
  /// (`is_sun_drawn`).
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport, is_sun_drawn: bool) {
    applied.height_fog = self.fog.get_applied();
    applied.sun = self.get_shown_flare().filter(|_| is_sun_drawn).map(str::to_owned);
  }

  /// Returns the name of the lens flare shown, if any.
  fn get_shown_flare(&self) -> Option<&str> {
    self.flares.get_shown()
  }

  /// Returns the spot meter's last reading, or `None` while the view does not meter.
  pub(crate) fn take_meter_reading(&mut self) -> Option<RenderMeterReading> {
    self.meter.take_reading()
  }

  /// Adds the shadowed lights' volumes, or the froxels in place of them, then composites the sun's shafts over the
  /// scene.
  ///
  /// Returns the record for every later pass. Its scene is the target the frame draws into from here on: the last
  /// frame's while it is kept, since nothing reads it any more.
  pub(crate) fn add_shafts<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    ShaftInputs { lights, atlas }: ShaftInputs<'a>,
  ) -> ViewRecord<'a> {
    let shafts: VolumetricShafts =
      self
        .volumetric
        .add_passes(GraphDeclaration::new(graph, bindings, runtime), record, lights, atlas);

    let scene: GraphTexture =
      self
        .sun_shafts
        .add_passes(GraphDeclaration::new(graph, bindings, runtime), record, shafts);

    ViewRecord {
      handles: ViewTargetHandles {
        scene,
        previous: None,
        ..record.handles
      },
      ..record
    }
  }

  /// Adds the thunder's strike over the scene, while a bolt strikes.
  pub(crate) fn add_thunder<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) {
    self
      .thunder
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), record);
  }

  /// Adds the lens flares and the scattering fog over the frame after its transparent layers, then the spot meter that
  /// reads the result.
  ///
  /// Returns the record for every later pass, whose scene is the fog's target where the fog scattered.
  pub(crate) fn add_over_lit<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) -> ViewRecord<'a> {
    self
      .flares
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), record);

    let scene: GraphTexture = self
      .fog
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), record);
    let fogged: ViewRecord<'a> = record.with_scene(scene);

    self
      .meter
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), fogged);

    fogged
  }
}

view_units!(EffectStage {
  volumetric,
  sun_shafts,
  thunder,
  flares,
  fog,
  meter,
});
