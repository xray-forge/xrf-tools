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

/// What the game reads from the tree as play asks for it, kept for the game beside the configs and left out of saves
/// and digests. The rule, after `xrf_job::ReadAhead`: an entry depends only on the tree, the played level and its key,
/// and is read when first asked, so a cold cache and a warm cache step alike; a travel forgets what the level left
/// gave ([`Self::enter_level`]).
pub struct GameCaches {
  /// The body model of every visual a creature has worn on the played level, read the first time one is; read
  /// through [`Self::body_models_mut`].
  body_models: BodyModelCache,
  /// The bones of every creature off its feet at the last tick's end; read through [`Self::get_fallen_poses`].
  fallen_poses: FallenPoses,
  /// The shell of every visual a prop has stood in on the played level, read the first time one is; read through
  /// [`Self::shells_mut`].
  shells: ShellCache,
  /// What each visual a creature has worn gives its hits, read the first time a hit weighs one, or ahead as a body is
  /// given; read through [`Self::get_health_visuals`].
  health_visuals: CreatureVisualConfigs,
  /// How far every sound creatures were near carries to them, read at the start or the first time one is made,
  /// and kept through a travel, as sounds read alike on every level; read through [`Self::sound_ranges_mut`].
  sound_ranges: SoundRangeCache,
  /// Every object's custom data, which death loot and supplies read, each packet's text parsed the first time it is
  /// asked for; read through [`Self::get_custom_data`].
  custom_data: GameCustomData,
}

impl GameCaches {
  /// Creates the caches over `body_models`, `shells`, `sound_ranges` and `custom_data`, no health visual read yet.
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

  /// Reads body models and shells through `visuals`, the level the game now plays, forgetting every one read through
  /// the level before and every health visual its skeletons gave: a level's visuals look beside it first, so a name
  /// can read otherwise there, and each is read again when asked, as a game opened on this level reads it. The
  /// custom data, read from the spawn, and the sounds' ranges, alike on every level, stay.
  pub(crate) fn enter_level(&mut self, visuals: GameLevelVisuals) {
    let GameLevelVisuals { skeletons, shells } = visuals;

    self.body_models.set_source(skeletons);
    self.fallen_poses.clear();
    self.shells.set_source(shells);
    self.health_visuals = CreatureVisualConfigs::default();
  }

  /// Lends the body models to a reader that gives bodies or reads a save, the step's door to them: every read through
  /// it fills on a miss ([`BodyModelCache::find_or_read`]), so it reads the same whatever was read before.
  pub(crate) fn body_models_mut(&mut self) -> &mut BodyModelCache {
    &mut self.body_models
  }

  /// Returns the body models shared, through which no set is read, each read taking them mutably
  /// ([`Self::body_models_mut`]): for a reader of the bone materials' ids, such as bullets meeting bodies, or the
  /// counts.
  pub(crate) fn get_body_models(&self) -> &BodyModelCache {
    &self.body_models
  }

  /// Returns the bones of those off their feet, for a reader that poses on a miss.
  pub(crate) fn get_fallen_poses(&self) -> &FallenPoses {
    &self.fallen_poses
  }

  /// Lends the bones of those off their feet to the step that poses them and to a load, which replaces their rows.
  pub(crate) fn fallen_poses_mut(&mut self) -> &mut FallenPoses {
    &mut self.fallen_poses
  }

  /// Lends the shells to a reader that stands props as obstacles, the step's door to them: every read through it fills
  /// on a miss ([`ShellCache::find_or_read`]), so it reads the same whatever was read before.
  pub(crate) fn shells_mut(&mut self) -> &mut ShellCache {
    &mut self.shells
  }

  /// Lends how far sounds carry to a reader that has creatures hear, the step's door to it: every read through it fills
  /// on a miss ([`SoundRangeCache::find_or_read`]), so it reads the same whatever was read before.
  pub(crate) fn sound_ranges_mut(&mut self) -> &mut SoundRangeCache {
    &mut self.sound_ranges
  }

  /// Starts reading on the caches' pool each body model of the visuals `creatures` names and each shell of those
  /// `props` names not yet read, for objects soon to come online: what each reads as is the same whether its read ran
  /// ahead or not.
  pub(crate) fn read_ahead<'a>(
    &mut self,
    creatures: impl IntoIterator<Item = &'a str>,
    props: impl IntoIterator<Item = &'a str>,
  ) {
    self.body_models.read_ahead(creatures);
    self.shells.read_ahead(props);
  }

  /// Returns what each visual read gives its creatures' hits, having first read through `configs` each visual of
  /// `bodies` not yet read, the step's door to them: a step passes every body whose visual it is about to weigh, so it
  /// weighs the same whatever was read before. Without configs nothing is read, and no visual changes a hit.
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

  /// Returns what each visual read so far gives its creatures' hits, reading none: for a reader that steps nothing,
  /// such as the inspector.
  pub fn peek_health_visuals(&self) -> &CreatureVisualConfigs {
    &self.health_visuals
  }

  /// Returns `record`'s custom data, its packet's text parsed the first time it is asked for, else its section's file
  /// ([`GameCustomData::get`]): every read parses on a miss, so it reads the same whatever was parsed before.
  pub(crate) fn get_custom_data(&mut self, record: &ObjectRecord) -> Option<Arc<ConfigFile>> {
    self.custom_data.get(record)
  }

  /// Lends the custom data to a reader of several objects' custom data and its errors, such as supplies; its every
  /// read of a packet's text parses on a miss as [`Self::get_custom_data`] does.
  pub(crate) fn custom_data_mut(&mut self) -> &mut GameCustomData {
    &mut self.custom_data
  }

  /// Puts `custom_data` in place of the custom data the caches hold.
  #[cfg(test)]
  pub(crate) fn set_custom_data(&mut self, custom_data: GameCustomData) {
    self.custom_data = custom_data;
  }

  /// Puts `sound_ranges` in place of the sounds' ranges the caches hold.
  #[cfg(test)]
  pub(crate) fn set_sound_ranges(&mut self, sound_ranges: SoundRangeCache) {
    self.sound_ranges = sound_ranges;
  }

  /// Puts `body_models` and `shells` in place of the caches' own, such as caches reading ahead on a pool of the test's.
  #[cfg(test)]
  pub(crate) fn set_visual_caches(&mut self, body_models: BodyModelCache, shells: ShellCache) {
    self.body_models = body_models;
    self.shells = shells;
  }

  /// Forgets every entry read as play asked, keeping what each is read through, the played level's visuals among it,
  /// so the caches hold what a load on this level in a new process opens with: that opens the save's spawn again and
  /// reads its custom data texts and files whole from the tree, as the start did, so the custom data forgets only the
  /// texts it parsed.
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
