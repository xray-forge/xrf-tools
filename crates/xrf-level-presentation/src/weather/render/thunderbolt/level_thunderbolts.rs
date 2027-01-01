use xrf_environment::ThunderboltCollection;
use xrf_level_source::LevelWeatherSource;
use xrf_renderer_contract::{
  RenderLightningAssets, RenderLightningBolt, RenderLightningGlowMaterial, RenderLightningModel,
};
use xrf_visual::LightAnimatorDescription;
use xrf_world::{WorldThunderbolt, WorldThunderboltSettings, WorldThunderbolts};

use crate::weather::render::thunderbolt::level_bolt_reader::LevelBoltReader;
use crate::weather::render::{
  LevelThunderbolt, LevelThunderboltGradient, LevelThunderboltModel, LevelThunderboltSettings,
};

/// Thunderbolt data of a game: collections, bolts, their shared models and colour animations, and strike settings.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelThunderbolts {
  /// Every collection, including those only a hand-set keyframe can use.
  pub collections: Vec<ThunderboltCollection>,
  /// Bolts the collections name, without those the game lacks.
  pub bolts: Vec<LevelThunderbolt>,
  pub models: Vec<LevelThunderboltModel>,
  pub animators: Vec<LightAnimatorDescription>,
  /// Strike settings; `None` without `[environment]` and `[thunderbolt_common]`, which disables strikes.
  pub settings: Option<LevelThunderboltSettings>,
}

impl LevelThunderbolts {
  /// Reads every catalog collection and bolt, with models read and textures found through the level's search.
  pub fn read(source: &LevelWeatherSource<'_>) -> Self {
    let catalog = source.catalog;
    let mut reader: LevelBoltReader<'_, '_> = LevelBoltReader::open(source);
    let mut bolts: Vec<LevelThunderbolt> = Vec::new();

    for name in catalog
      .thunderbolt_collections
      .iter()
      .flat_map(|collection| &collection.thunderbolts)
    {
      if bolts.iter().any(|it| it.name == *name) {
        continue;
      }

      if let Some(bolt) = catalog.find_thunderbolt(name) {
        bolts.push(reader.read_bolt(name, bolt));
      }
    }

    Self {
      animators: reader.animators,
      bolts,
      collections: catalog.thunderbolt_collections.clone(),
      models: reader.models,
      settings: catalog
        .thunderbolt_settings
        .as_ref()
        .map(|settings| LevelThunderboltSettings::of(settings, catalog.engine)),
    }
  }
}

impl From<&LevelThunderbolts> for RenderLightningAssets {
  /// Returns what the renderer draws the bolts with, each at its index here, with textures by reference.
  fn from(thunderbolts: &LevelThunderbolts) -> Self {
    let glow = |gradient: &LevelThunderboltGradient| RenderLightningGlowMaterial {
      texture: gradient.texture.reference.clone(),
      blend: gradient.blend,
    };

    Self {
      bolts: thunderbolts
        .bolts
        .iter()
        .map(|bolt| RenderLightningBolt {
          model: bolt.model.map(|index| index as usize),
          top: glow(&bolt.top),
          center: glow(&bolt.center),
        })
        .collect(),
      models: thunderbolts
        .models
        .iter()
        .map(|model| RenderLightningModel {
          mesh: model.mesh.clone().into(),
          blend: model.blend,
        })
        .collect(),
    }
  }
}

impl From<LevelThunderbolts> for WorldThunderbolts {
  /// Returns what the world picks the strikes from. Each bolt names by its index here what it is drawn with.
  fn from(thunderbolts: LevelThunderbolts) -> Self {
    Self {
      settings: thunderbolts.settings.map(|settings| WorldThunderboltSettings {
        altitude: settings.altitude,
        delta_longitude: settings.delta_longitude,
        min_distance: settings.min_distance,
        tilt: settings.tilt,
        second_probability: settings.second_probability,
        sky_color: settings.sky_color,
        sun_color: settings.sun_color,
        fog_color: settings.fog_color,
      }),
      collections: thunderbolts
        .collections
        .into_iter()
        .map(|collection| (collection.name, collection.thunderbolts))
        .collect(),
      bolts: thunderbolts
        .bolts
        .into_iter()
        .enumerate()
        .map(|(drawn, bolt)| {
          (
            bolt.name,
            WorldThunderbolt {
              drawn,
              color: bolt.color.map(|index| index as usize),
              opacity: bolt.top.opacity,
              top_radius: bolt.top.radius,
              center_radius: bolt.center.radius,
            },
          )
        })
        .collect(),
      animators: thunderbolts.animators,
    }
  }
}
