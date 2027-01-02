use std::sync::Arc;
use std::time::Instant;

use xrf_renderer_contract::{
  RenderAppliedReport, RenderAssetSource, RenderLevelWeather, RenderLighting, RenderMeterReading,
};
use xrf_renderer_core::{GraphDeclaration, GraphTexture};
use xrf_renderer_scene::{LevelPrepare, ViewTargetHandles, WeatherTextureCache};

use crate::feature::effects::flares::flares_feature::FlaresFeature;
use crate::feature::effects::flares::sun_sprite::SunSprite;
use crate::feature::effects::lightning::lightning_feature::LightningFeature;
use crate::feature::image::meter::meter_feature::MeterFeature;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::view::view_units::view_units;
use crate::feature::weather::fog::fog_feature::FogFeature;
use crate::feature::weather::volumetric::shaft_inputs::ShaftInputs;
use crate::feature::weather::volumetric::volumetric_feature::VolumetricFeature;

/// Units laid over a view's lit frame before the resolve: the volumetric light, the lightning, the lens flares,
/// the scattering fog, and the spot meter that reads the result.
///
/// The translucent surfaces, the particles, the rain and the separable bloom are recorded between them.
pub struct EffectStage {
  volumetric: VolumetricFeature,
  lightning: LightningFeature,
  flares: FlaresFeature,
  fog: FogFeature,
  meter: MeterFeature,
}

impl Default for EffectStage {
  fn default() -> Self {
    Self::new()
  }
}

impl EffectStage {
  /// Creates the stage with nothing drawn yet.
  pub fn new() -> Self {
    Self {
      volumetric: VolumetricFeature::default(),
      lightning: LightningFeature::default(),
      flares: FlaresFeature::new(),
      fog: FogFeature::default(),
      meter: MeterFeature::default(),
    }
  }

  /// Takes over the froxels' textures of `last`.
  pub fn reuse_resources(&mut self, last: Self) {
    self.volumetric.reuse_resources(last.volumetric);
  }

  /// Requests the textures of the lens flares the `weather` shows now and fades to.
  pub fn request_textures(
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
  pub fn prepare(&mut self, frame: &ViewPrepare<'_>, level: &LevelPrepare, now: Instant) -> Option<SunSprite> {
    let (device, options, lighting) = (frame.device, frame.options, frame.lighting);
    let sun_sprite: Option<SunSprite> = self.flares.prepare(frame, now);

    self.lightning.prepare(frame);
    self.fog.prepare(
      options,
      lighting,
      Some(frame.drawn),
      level.time.now,
      level.camera_sky_visibility,
    );
    self.volumetric.prepare(device, options);
    self.meter.prepare(device, options);

    sun_sprite
  }

  /// Writes into `applied` what it draws this frame: the height fog, and the lens flare where the sky draws the sun
  /// (`is_sun_drawn`).
  pub fn describe(&self, applied: &mut RenderAppliedReport, is_sun_drawn: bool) {
    applied.height_fog = self.fog.get_applied();
    applied.sun = self.get_shown_flare().filter(|_| is_sun_drawn).map(str::to_owned);
  }

  /// Returns the name of the lens flare shown, if any.
  fn get_shown_flare(&self) -> Option<&str> {
    self.flares.get_shown()
  }

  /// Returns the spot meter's last reading, or `None` while the view does not meter.
  pub fn take_meter_reading(&mut self) -> Option<RenderMeterReading> {
    self.meter.take_reading()
  }

  /// Adds the volumetric light over the scene.
  ///
  /// Returns the record for every later pass. Its scene is the target the frame draws into from here on: the last
  /// frame's while it is kept, since nothing reads it any more.
  pub fn add_volumetric<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    ShaftInputs { lights, atlas }: ShaftInputs<'a>,
  ) -> ViewRecord<'a> {
    let scene: GraphTexture =
      self
        .volumetric
        .add_passes(GraphDeclaration::new(graph, bindings, runtime), record, lights, atlas);

    ViewRecord {
      handles: ViewTargetHandles {
        scene,
        previous: None,
        ..record.handles
      },
      ..record
    }
  }

  /// Adds the lightning over the scene, while a bolt strikes.
  pub fn add_lightning<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) {
    self
      .lightning
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), record);
  }

  /// Adds the lens flares and the scattering fog over the frame after its transparent layers, then the spot meter that
  /// reads the result.
  ///
  /// Returns the record for every later pass, whose scene is the fog's target where the fog scattered.
  pub fn add_over_lit<'a>(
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
  lightning,
  flares,
  fog,
  meter,
});
