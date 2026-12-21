use serde::Serialize;
use xrf_engine_target::XrayEngine;
use xrf_environment::{LevelWeather, SunPosition, ThunderboltCollection};
use xrf_level::LevelEnvModifier;

use crate::weather::{EnvironmentCycleEntry, LevelWeatherCycle, LevelWeatherTexture};

/// Everything a viewer plays the open level's weather from, as its engine loads it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelWeatherDescription {
  pub engine: XrayEngine,
  /// Resolved `weathers` of the level.
  pub weather: LevelWeather,
  /// Resolved cycles the game has, in offer order.
  pub offered: Vec<LevelWeatherCycle>,
  /// The cycle a viewer starts in, the game's own where the level offers none (`LevelEnvironment::get_start_cycle`);
  /// `None` only where the game has no cycle.
  pub start_cycle: Option<String>,
  /// Every game cycle, offered after the level's own.
  pub cycles: Vec<EnvironmentCycleEntry>,
  /// Every weather effect, played over a cycle.
  pub effects: Vec<LevelWeatherCycle>,
  /// Every thunderbolt collection, available to hand-set keyframes besides the level's own.
  pub thunderbolt_collections: Vec<ThunderboltCollection>,
  /// The extended engine's sun position table, midnight first; `None` on the vanilla engine.
  pub sun_table: Option<Vec<SunPosition>>,
  /// Level-local overrides from `level.env_mod`; empty when absent.
  pub modifiers: Vec<LevelEnvModifier>,
  /// Every sky the cycles and effects name, for hand-set keyframes.
  pub skies: Vec<LevelWeatherTexture>,
  /// Every clouds texture they name.
  pub clouds: Vec<LevelWeatherTexture>,
  /// Every lens flare a keyframe can name by `sun`: `suns.ltx` sections, plus any `system.ltx` section on the vanilla
  /// engine.
  pub suns: Vec<String>,
}
