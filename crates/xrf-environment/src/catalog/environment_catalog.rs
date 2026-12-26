use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;

use crate::definition::ambient::{Ambient, AmbientEffect, LevelAmbients, SoundChannel};
use crate::definition::sun::{LensFlare, SunTable};
use crate::definition::thunderbolt::{Thunderbolt, ThunderboltCollection, ThunderboltSettings};
use crate::level::WeatherGraphs;
use crate::section::finding::EnvironmentFinding;
use crate::weather::{WeatherCycle, WeatherCycleId, WeatherCycleKind, WeatherKey};

/// A game's environment configs under `configs\environment` as its engine reads them, with every problem found.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentCatalog {
  /// The engine the configs were read as.
  pub engine: XrayEngine,
  /// Every config read, as logical paths, sorted.
  pub configs: Vec<String>,
  /// The days, `environment\weathers`.
  pub cycles: Vec<WeatherCycle>,
  /// The effects, `environment\weather_effects`.
  pub effects: Vec<WeatherCycle>,
  /// `suns.ltx`, and any `system.ltx` section a keyframe names in its place on the vanilla engine.
  pub suns: Vec<LensFlare>,
  /// The extended engine's `sun_positions.ltx`; none on the vanilla engine, which has no table.
  pub sun_table: Option<SunTable>,
  pub thunderbolt_collections: Vec<ThunderboltCollection>,
  pub thunderbolts: Vec<Thunderbolt>,
  /// `environment.ltx`'s `[environment]`, or `system.ltx`'s `[thunderbolt_common]` on the vanilla engine without that
  /// file.
  pub thunderbolt_settings: Option<ThunderboltSettings>,
  pub ambients: Vec<Ambient>,
  /// Each level's own ambients, `environment\ambients\<level>.ltx`.
  pub level_ambients: Vec<LevelAmbients>,
  pub sound_channels: Vec<SoundChannel>,
  pub ambient_effects: Vec<AmbientEffect>,
  pub graphs: WeatherGraphs,
  pub findings: Vec<EnvironmentFinding>,
}

impl EnvironmentCatalog {
  /// Returns the findings of one config file, in the catalog's order.
  pub fn list_findings_of<'a>(&'a self, file: &str) -> impl Iterator<Item = &'a EnvironmentFinding> {
    self.findings.iter().filter(move |finding| finding.file == file)
  }

  pub fn find_cycle(&self, name: &str) -> Option<&WeatherCycle> {
    self.cycles.iter().find(|cycle| cycle.name == name)
  }

  pub fn find_effect(&self, name: &str) -> Option<&WeatherCycle> {
    self.effects.iter().find(|effect| effect.name == name)
  }

  /// Returns the cycle or effect of an id.
  pub fn find_by_id(&self, id: &WeatherCycleId) -> Option<&WeatherCycle> {
    match id.kind {
      WeatherCycleKind::Cycle => self.find_cycle(&id.name),
      WeatherCycleKind::Effect => self.find_effect(&id.name),
    }
  }

  pub fn find_sun(&self, name: &str) -> Option<&LensFlare> {
    self.suns.iter().find(|sun| sun.name == name)
  }

  pub fn find_thunderbolt_collection(&self, name: &str) -> Option<&ThunderboltCollection> {
    self
      .thunderbolt_collections
      .iter()
      .find(|collection| collection.name == name)
  }

  pub fn find_thunderbolt(&self, name: &str) -> Option<&Thunderbolt> {
    self.thunderbolts.iter().find(|thunderbolt| thunderbolt.name == name)
  }

  pub fn find_ambient(&self, name: &str) -> Option<&Ambient> {
    self.ambients.iter().find(|ambient| ambient.name == name)
  }

  pub fn find_level_ambients(&self, level: &str) -> Option<&LevelAmbients> {
    self.level_ambients.iter().find(|ambients| ambients.level == level)
  }

  /// Returns the ambient a keyframe names, as it plays on a level.
  ///
  /// The level's own section replaces the shared one of its name, as in `load_level_specific_ambients`. A name without
  /// a shared section finds nothing.
  pub fn find_level_ambient(&self, level: &str, name: &str) -> Option<&Ambient> {
    let shared: &Ambient = self.find_ambient(name)?;

    Some(
      self
        .find_level_ambients(level)
        .and_then(|ambients| ambients.ambients.iter().find(|ambient| ambient.name == name))
        .unwrap_or(shared),
    )
  }

  pub fn find_sound_channel(&self, name: &str) -> Option<&SoundChannel> {
    self.sound_channels.iter().find(|channel| channel.name == name)
  }

  pub fn find_ambient_effect(&self, name: &str) -> Option<&AmbientEffect> {
    self.ambient_effects.iter().find(|effect| effect.name == name)
  }

  /// Counts the keyframes of the cycles and effects that write each value of a text key, leaving out empty values.
  pub fn count_texts(&self, key: WeatherKey) -> BTreeMap<String, u32> {
    let mut counts: BTreeMap<String, u32> = BTreeMap::new();

    for keyframe in self
      .cycles
      .iter()
      .chain(&self.effects)
      .flat_map(|cycle| &cycle.keyframes)
    {
      let text: &str = keyframe.section.get_text(key, self.engine);

      if !text.is_empty() {
        *counts.entry(text.to_owned()).or_default() += 1;
      }
    }

    counts
  }
}
