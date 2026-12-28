use serde::Serialize;
use xray_level::LevelEnvModifier;
use xrf_engine_target::XrayEngine;
use xrf_environment::{LevelWeather, SunPosition, ThunderboltCollection};

use crate::weather::{EnvironmentCycleEntry, LevelWeatherCycle, LevelWeatherTexture};

/// Weather of the open level as its engine loads it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelWeatherDescription {
  pub engine: XrayEngine,
  /// Resolved `weathers` of the level.
  pub weather: LevelWeather,
  /// Resolved cycles the game has, in offer order.
  pub offered: Vec<LevelWeatherCycle>,
  /// Cycle a viewer starts in (`LevelEnvironment::get_start_cycle`); `None` when the game has no cycle.
  pub start_cycle: Option<String>,
  /// Every cycle of the game.
  pub cycles: Vec<EnvironmentCycleEntry>,
  /// Every weather effect, played over a cycle.
  pub effects: Vec<LevelWeatherCycle>,
  /// Every thunderbolt collection of the game.
  pub thunderbolt_collections: Vec<ThunderboltCollection>,
  /// Sun position table of the extended engine, midnight first; `None` on the vanilla engine.
  pub sun_table: Option<Vec<SunPosition>>,
  /// Level-local overrides from `level.env_mod`; empty when absent.
  pub modifiers: Vec<LevelEnvModifier>,
  /// Every sky texture the cycles and effects name.
  pub skies: Vec<LevelWeatherTexture>,
  /// Every clouds texture the cycles and effects name.
  pub clouds: Vec<LevelWeatherTexture>,
  /// Every lens flare a keyframe can name by `sun`: `suns.ltx` sections, plus any `system.ltx` section on the vanilla
  /// engine.
  pub suns: Vec<String>,
}
