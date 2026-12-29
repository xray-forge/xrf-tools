use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_game_body::{BodyModelCache, CreatureBody};
use xrf_game_collision::ShellCache;
use xrf_game_config::{ConfigFile, ConfigSource};
use xrf_game_health::{CreatureVisualConfig, CreatureVisualConfigs};
use xrf_game_objects::ObjectRecord;
use xrf_game_sound::SoundRangeCache;

use crate::body::fallen_poses::FallenPoses;
use crate::hit::game_health_visuals::GameHealthVisuals;
use crate::spawn::game_custom_data::GameCustomData;
use crate::state::level::game_level_visuals::GameLevelVisuals;

/// Data the game reads from the tree on demand, left out of saves and digests.
///
/// An entry depends only on the tree, the played level and its key, and is read on first use, so cold and warm caches
/// step alike (as in `xrf_job::ReadAhead`). A level change drops what the old level gave ([`Self::enter_level`]).
pub struct GameCaches {
  /// Body model of every visual a creature wore on the played level; read through [`Self::body_models_mut`].
  body_models: BodyModelCache,
  /// Bones of every creature off its feet at the end of the last tick; read through [`Self::get_fallen_poses`].
  fallen_poses: FallenPoses,
  /// Shell of every visual a prop had on the played level; read through [`Self::shells_mut`].
  shells: ShellCache,
  /// Effect of each creature visual on its hits, read when a hit first needs it or as a body is created; read through
  /// [`Self::get_health_visuals`].
  health_visuals: CreatureVisualConfigs,
  /// Distances at which creatures hear sounds, read at the start or on first use; read through
  /// [`Self::sound_ranges_mut`]. Kept through a level change, as sounds are the same on every level.
  sound_ranges: SoundRangeCache,
  /// Custom data of objects, which death loot and supplies read; a placed object's text is parsed on first use.
  /// Read through [`Self::get_custom_data`].
  custom_data: GameCustomData,
}

impl GameCaches {
  /// Creates the caches from their parts, with no health visual read yet.
  pub(crate) fn new(
    body_models: BodyModelCache,
    shells: ShellCache,
    sound_ranges: SoundRangeCache,
    custom_data: GameCustomData,
  ) -> Self {
    Self {
      body_models,
      fallen_poses: FallenPoses::default(),
      shells,
      health_visuals: CreatureVisualConfigs::default(),
      sound_ranges,
      custom_data,
    }
  }

  /// Switches to the `visuals` of the level the game now plays, dropping all body models, shells and health visuals.
  ///
  /// A level's visuals are looked up beside it first, so a name can mean another model there. Sound ranges stay, as
  /// they are the same on every level. Custom data goes by the level's objects ([`GameCustomData::enter_level`]).
  pub(crate) fn enter_level(&mut self, visuals: GameLevelVisuals) {
    let GameLevelVisuals { skeletons, shells } = visuals;

    self.body_models.set_source(skeletons);
    self.fallen_poses.clear();
    self.shells.set_source(shells);
    self.health_visuals = CreatureVisualConfigs::default();
  }

  /// Returns the body models for reading; a miss reads the model ([`BodyModelCache::find_or_read`]), so results do not
  /// depend on earlier reads.
  pub(crate) fn body_models_mut(&mut self) -> &mut BodyModelCache {
    &mut self.body_models
  }

  /// Returns the body models without reading any, for the bone materials' ids or the counts. [`Self::body_models_mut`]
  /// reads them.
  pub(crate) fn get_body_models(&self) -> &BodyModelCache {
    &self.body_models
  }

  /// Returns the bones of creatures off their feet; a reader must pose a missing one itself.
  pub(crate) fn get_fallen_poses(&self) -> &FallenPoses {
    &self.fallen_poses
  }

  /// Returns the bones of creatures off their feet for the step that poses them and for a load, which replaces them.
  pub(crate) fn fallen_poses_mut(&mut self) -> &mut FallenPoses {
    &mut self.fallen_poses
  }

  /// Returns the shells for reading; a miss reads the shell ([`ShellCache::find_or_read`]), so results do not depend on
  /// earlier reads.
  pub(crate) fn shells_mut(&mut self) -> &mut ShellCache {
    &mut self.shells
  }

  /// Returns the sound ranges for reading; a miss reads the range ([`SoundRangeCache::find_or_read`]), so results do
  /// not depend on earlier reads.
  pub(crate) fn sound_ranges_mut(&mut self) -> &mut SoundRangeCache {
    &mut self.sound_ranges
  }

  /// Starts reading missing body models of `creatures` and shells of `props` on the caches' pool, for objects soon
  /// online. This changes no result, only when files are read.
  pub(crate) fn read_ahead<'a>(
    &mut self,
    creatures: impl IntoIterator<Item = &'a str>,
    props: impl IntoIterator<Item = &'a str>,
  ) {
    self.body_models.read_ahead(creatures);
    self.shells.read_ahead(props);
  }

  /// Returns what each visual adds to its creatures' hits, after reading the missing visuals of `bodies` through
  /// `configs`.
  ///
  /// A step passes every body whose visual it is about to use, so results do not depend on earlier reads. Without
  /// configs nothing is read and no visual changes a hit.
  pub(crate) fn get_health_visuals<'a>(
    &mut self,
    configs: Option<&dyn ConfigSource>,
    bodies: impl IntoIterator<Item = &'a CreatureBody>,
  ) -> &CreatureVisualConfigs {
    if let Some(configs) = configs {
      let reader: GameHealthVisuals<'_> = GameHealthVisuals { configs };

      for body in bodies {
        if !self.health_visuals.contains(&body.visual) {
          let config: Arc<CreatureVisualConfig> = reader.read(body);

          self.health_visuals.insert(&body.visual, &config);
        }
      }
    }

    &self.health_visuals
  }

  /// Returns the health visuals read so far without reading any, for readers outside the step, such as the inspector.
  pub fn peek_health_visuals(&self) -> &CreatureVisualConfigs {
    &self.health_visuals
  }

  /// Returns the custom data of `record`: its own text, parsed on first use, or else its entity's file
  /// ([`GameCustomData::get`]).
  pub(crate) fn get_custom_data(&mut self, record: &ObjectRecord) -> Option<Arc<ConfigFile>> {
    self.custom_data.get(record)
  }

  /// Returns the custom data for readers of several objects and of parse errors, such as supplies.
  pub(crate) fn custom_data_mut(&mut self) -> &mut GameCustomData {
    &mut self.custom_data
  }

  #[cfg(test)]
  pub(crate) fn set_custom_data(&mut self, custom_data: GameCustomData) {
    self.custom_data = custom_data;
  }

  #[cfg(test)]
  pub(crate) fn set_sound_ranges(&mut self, sound_ranges: SoundRangeCache) {
    self.sound_ranges = sound_ranges;
  }

  #[cfg(test)]
  pub(crate) fn set_visual_caches(&mut self, body_models: BodyModelCache, shells: ShellCache) {
    self.body_models = body_models;
    self.shells = shells;
  }

  /// Drops every entry read on demand but keeps the sources, including the played level's visuals.
  ///
  /// The caches then hold what a load on this level in a new process starts with. That load reads the custom data files
  /// whole from the tree, so only parsed texts are dropped here.
  pub fn clear(&mut self) {
    let Self {
      body_models,
      fallen_poses,
      shells,
      health_visuals,
      sound_ranges,
      custom_data,
    } = self;

    body_models.clear();
    fallen_poses.clear();
    shells.clear();
    *health_visuals = CreatureVisualConfigs::default();
    sound_ranges.clear();
    custom_data.clear();
  }
}

impl Debug for GameCaches {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("GameCaches")
      .field("body_models", &self.body_models)
      .field("shells", &self.shells)
      .field("health_visuals", &self.health_visuals.count())
      .field("sound_ranges", &self.sound_ranges)
      .finish_non_exhaustive()
  }
}
