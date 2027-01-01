use xrf_renderer_contract::WeatherTextureKind;
use xrf_renderer_core::{GraphDeclaration, StorageArray, UniformBinding};

use crate::feature::effects::lightning::drawn_strike::DrawnStrike;
use crate::feature::effects::lightning::lightning_models::LightningModels;
use crate::feature::effects::lightning::lightning_parameters::LightningParameters;
use crate::feature::effects::lightning::lightning_strike_uniform::LightningStrikeUniform;
use crate::feature::effects::over_scene::add_over_scene;
use crate::feature::effects::weather_built::WeatherBuilt;
use crate::feature::effects::weather_model_buffers::WeatherModelBuffers;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_prepare::ViewPrepare;

/// Lightning strike, while a bolt strikes and the view shows it: every bolt model of the level's weather, the uniform
/// placing the strike, and what its model and two glows bind and draw.
#[derive(Default)]
pub(crate) struct LightningFeature {
  models: Option<WeatherBuilt<LightningModels>>,
  uniform: LightningStrikeUniform,
  /// Strike drawn, `None` while no bolt strikes.
  strike: Option<DrawnStrike>,
}

impl LightningFeature {
  /// Prepares this frame's strike, while a bolt strikes and the view is lit, building the bolt models once for the
  /// level's weather.
  pub(crate) fn prepare(
    &mut self,
    &ViewPrepare {
      device,
      options,
      lighting,
      weather,
      weather_textures,
      ..
    }: &ViewPrepare<'_>,
  ) {
    self.strike = None;

    let (Some(weather), Some(strike)) = (weather, &lighting.lightning_strike) else {
      return;
    };
    let Some(lightning) = weather.lightning.as_ref().filter(|_| options.mode.is_lit) else {
      return;
    };
    let Some(bolt) = lightning.bolts.get(strike.bolt) else {
      return;
    };

    let models: &LightningModels = WeatherBuilt::follow(&mut self.models, weather, || LightningModels {
      bolts: lightning
        .models
        .iter()
        .map(|model| WeatherModelBuffers::new(device, Some(&model.mesh)))
        .collect(),
      empty: WeatherModelBuffers::new(device, None),
    });
    let model = bolt
      .model
      .and_then(|index| Some((models.bolts.get(index)?, lightning.models.get(index)?)));
    let flat = |reference: &str| {
      weather_textures
        .get_view(Some(reference), WeatherTextureKind::Flat)
        .clone()
    };
    let model_texture: &str = model.map_or("", |(_, model)| model.mesh.texture.as_str());

    self.uniform = LightningStrikeUniform::new(strike);
    self.strike = Some(DrawnStrike {
      textures: [flat(model_texture), flat(&bolt.top.texture), flat(&bolt.center.texture)],
      blends: [
        model.map(|(_, model)| model.blend).unwrap_or_default(),
        bolt.top.blend,
        bolt.center.blend,
      ],
      model: bolt.model.filter(|_| model.is_some()),
      model_indices: model.map_or(0, |(buffers, _)| buffers.index_count),
    });
  }

  /// Adds the bolt's model, then each glow's quad, over the scene through the frame's `lighting`. Adds nothing while no
  /// bolt strikes.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      handles,
      lit,
      ..
    }: ViewRecord<'a>,
  ) {
    let lighting: UniformBinding<LightingUniform> = lit.lighting;
    let (Some(drawn), Some(models)) = (&self.strike, &self.models) else {
      return;
    };
    let models: &LightningModels = models.get();
    let strike: UniformBinding<LightningStrikeUniform> = runtime.push_uniform(&self.uniform);
    let entries: [LightningParameters<'_>; 3] = [(0, models.get(drawn.model)), (1, &models.empty), (2, &models.empty)]
      .map(|(entry, buffers)| LightningParameters {
        strike,
        strike_texture: bindings.import_view(&mut *graph, "lightning texture", &drawn.textures[entry]),
        strike_sampler: passes.effects.lightning.get_sampler(),
        model_vertices: StorageArray::new(bindings.import_buffer(&mut *graph, "lightning vertices", &buffers.vertices)),
        model_indices: StorageArray::new(bindings.import_buffer(&mut *graph, "lightning indices", &buffers.indices)),
        lighting,
      });
    let (blends, model_indices) = (drawn.blends, drawn.model_indices);

    entries
      .iter()
      .fold(
        add_over_scene(&mut *graph, handles, "lightning"),
        |builder, parameters| builder.parameters(parameters),
      )
      .record(move |context| {
        passes
          .effects
          .lightning
          .record(context, view, &entries, blends, model_indices);
      });
  }
}

impl ViewFeature for LightningFeature {}
