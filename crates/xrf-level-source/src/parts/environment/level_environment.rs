use std::sync::Arc;

use xrf_environment::{EnvironmentCatalog, LevelWeather, SunTable, WeatherCycle, WeatherCycleId, WeatherKey};
use xrf_error::{XrfError, XrfResult};
use xrf_level::{LevelEnvModFile, LevelEnvModifier};
use xrf_session::SessionSnapshot;
use xrf_vfs::XraySearch;

use crate::level::SelectedLevel;
use crate::parts::LevelWeatherPart;
use crate::report::LevelReport;
use crate::weather::{
  EnvironmentCycleEntry, LevelWeatherCycle, LevelWeatherDescription, LevelWeatherSource, LevelWeatherTexture,
};

/// Game environment configs as the level's engine reads them, and the cycles the level plays; kept as
/// `LevelEnvironmentPart`.
pub struct LevelEnvironment {
  pub catalog: Arc<EnvironmentCatalog>,
  pub weather: LevelWeather,
}

impl LevelEnvironment {
  /// Describes everything the viewer plays the level's weather from, recording the level file reads in the weather
  /// part.
  pub fn describe(&self, current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> LevelWeatherDescription {
    LevelWeatherPart::record(current, search, |search| self.describe_recorded(current, search))
  }

  /// Builds the description, reading everything through `search`.
  fn describe_recorded(&self, current: &SelectedLevel, search: &XraySearch) -> LevelWeatherDescription {
    let catalog: &EnvironmentCatalog = &self.catalog;
    let offered: Vec<&WeatherCycle> = self.list_offered();
    let source: LevelWeatherSource<'_> = self.get_source(current, search);

    LevelWeatherDescription {
      cycles: catalog
        .cycles
        .iter()
        .map(|cycle| EnvironmentCycleEntry::of(cycle, catalog))
        .collect(),
      effects: catalog
        .effects
        .iter()
        .map(|effect| LevelWeatherCycle::of(effect, catalog))
        .collect(),
      engine: catalog.engine,
      modifiers: Self::read_modifiers(current, search),
      clouds: self.list_textures(&source, WeatherKey::CloudsTexture),
      skies: self.list_textures(&source, WeatherKey::SkyTexture),
      suns: catalog.suns.iter().map(|sun| sun.name.clone()).collect(),
      offered: offered
        .iter()
        .map(|cycle| LevelWeatherCycle::of(cycle, catalog))
        .collect(),
      start_cycle: self.get_start_cycle().map(|cycle| cycle.name.clone()),
      sun_table: catalog.sun_table.as_ref().map(SunTable::list_positions),
      thunderbolt_collections: catalog.thunderbolt_collections.clone(),
      weather: self.weather.clone(),
    }
  }

  /// Reads any game cycle or effect as the level's engine loads it, offered by the level or not.
  ///
  /// # Errors
  ///
  /// Returns an error when the game has no cycle or effect `id`.
  pub fn read_cycle(&self, id: &WeatherCycleId) -> XrfResult<LevelWeatherCycle> {
    self
      .catalog
      .find_by_id(id)
      .map(|cycle| LevelWeatherCycle::of(cycle, &self.catalog))
      .ok_or_else(|| {
        XrfError::not_found(format!(
          "There is no {} '{}'",
          id.kind.get_subject().to_lowercase(),
          id.name
        ))
      })
  }

  /// Returns the source the level's cycles are read against, with textures found in `search`.
  pub(crate) fn get_source<'a>(&'a self, current: &SelectedLevel, search: &'a XraySearch) -> LevelWeatherSource<'a> {
    LevelWeatherSource {
      catalog: &self.catalog,
      search,
      scope: current.source.get_texture_scope(),
    }
  }

  /// Lists each texture of `key` the cycles and effects name, once, with its keyframe count.
  fn list_textures(&self, source: &LevelWeatherSource<'_>, key: WeatherKey) -> Vec<LevelWeatherTexture> {
    self
      .catalog
      .count_texts(key)
      .into_iter()
      .map(|(reference, uses)| LevelWeatherTexture {
        texture: source.locate(&reference),
        uses,
      })
      .collect()
  }

  /// Returns the cycle a viewer starts the level in: the first it offers, else, where its `weathers` resolves to no
  /// cycle the game has (a key its game's own scripts compose cycle names from), the game's `[default]`, which a level
  /// writing no `weathers` plays, or its first cycle by name. `None` only where the game has no cycle.
  pub fn get_start_cycle(&self) -> Option<&WeatherCycle> {
    self
      .list_offered()
      .first()
      .copied()
      .or_else(|| self.catalog.find_cycle(LevelWeather::DEFAULT_KEY))
      .or_else(|| self.catalog.cycles.first())
  }

  /// Lists the cycles the level's `weathers` resolves to that the game has, each once, in offer order.
  pub fn list_offered(&self) -> Vec<&WeatherCycle> {
    let mut offered: Vec<&WeatherCycle> = Vec::new();

    for option in &self.weather.options {
      if let Some(cycle) = self.catalog.find_cycle(&option.cycle)
        && !offered.iter().any(|it| it.name == cycle.name)
      {
        offered.push(cycle);
      }
    }

    offered
  }

  /// Reads the level's `level.env_mod`; empty when missing, and logged and skipped when unreadable.
  pub fn read_modifiers(current: &SelectedLevel, search: &XraySearch) -> Vec<LevelEnvModifier> {
    current
      .source
      .read_optional_file(search, LevelWeatherPart::ENV_MOD_FILE)
      .and_then(|bytes| bytes.map(LevelEnvModFile::read_from_bytes).transpose())
      .inspect_err(|error| LevelReport::unreadable_modifiers(&current.source, error))
      .ok()
      .flatten()
      .map_or_else(Vec::new, |file| file.modifiers)
  }
}
