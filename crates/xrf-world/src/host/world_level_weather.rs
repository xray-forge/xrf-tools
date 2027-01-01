use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_environment::{SunPosition, WeatherDescriptor, WeatherModifier};
use xrf_renderer_contract::RenderLevelWeather;

use crate::host::sound::world_sound::WorldSound;
use crate::host::sound::world_sound_channel::WorldSoundChannel;
use crate::host::weather::world_thunderbolts::WorldThunderbolts;
use crate::host::world_ambient::WorldAmbient;
use crate::host::world_ambient_effect::WorldAmbientEffect;

/// Weather data of an open level, shared by every cycle it plays.
#[derive(Clone, Debug, Default)]
pub struct WorldLevelWeather {
  /// Data the renderer draws the weather with, passed to every frame.
  pub render: Arc<RenderLevelWeather>,
  /// Engine whose rules apply to the configs, the sky and the shading.
  pub engine: XrayEngine,
  /// Weather effects of the game by name, each sorted by time from its start.
  pub effects: HashMap<String, Vec<WeatherDescriptor>>,
  /// Volumes of the level's `level.env_mod`.
  pub modifiers: Vec<WeatherModifier>,
  /// Sun positions of the extended engine, midnight first; `None` on the vanilla engine.
  pub sun_table: Option<Vec<SunPosition>>,
  /// Ambients that a keyframe's `ambient` can name, by section name, as played on this level.
  pub ambients: HashMap<String, WorldAmbient>,
  /// Effects an ambient can play, by section name.
  pub ambient_effects: HashMap<String, WorldAmbientEffect>,
  /// Sound channels an ambient can play, by section name.
  pub sound_channels: HashMap<String, WorldSoundChannel>,
  /// Thunderbolts that the weather's collections name.
  pub thunderbolts: WorldThunderbolts,
  /// Rain loop, `ambient\rain`.
  pub rain_sound: Option<WorldSound>,
  /// Thunderbolt sounds by section name; a bolt without one is silent.
  pub thunder_sounds: HashMap<String, WorldSound>,
}
