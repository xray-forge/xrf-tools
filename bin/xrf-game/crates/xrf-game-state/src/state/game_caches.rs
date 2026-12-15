use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_game_body::{CreatureBody, HitBoxCache};
use xrf_game_collision::ShellCache;
use xrf_game_config::ConfigFile;
use xrf_game_health::{CreatureVisualConfig, CreatureVisualConfigs};
use xrf_game_objects::ObjectRecord;

use crate::hit::game_health_visuals::GameHealthVisuals;
use crate::host::game_configs::GameConfigs;
use crate::spawn::game_custom_data::GameCustomData;

/// What the game reads from the tree as play asks for it, kept for the game beside the configs and left out of saves
/// and digests. The rule, after `xrf_job::ReadAhead`: an entry depends only on the tree, the played level and its key,
/// and is read when first asked, so a cold cache and a warm cache step alike.
pub struct GameCaches {
  /// The hitbox set of every visual a creature has worn, read the first time one is.
  pub hit_boxes: HitBoxCache,
  /// The shell of every visual a prop has stood in, read the first time one is.
  pub shells: ShellCache,
  /// What each visual a creature has worn gives its hits, read the first time a hit weighs one, or ahead as a body is
  /// given; read through [`Self::get_health_visuals`].
  health_visuals: CreatureVisualConfigs,
  /// Every object's custom data, which death loot and supplies read, each packet's text parsed the first time it is
  /// asked for; read through [`Self::get_custom_data`].
  custom_data: GameCustomData,
}

impl GameCaches {
  /// Creates the caches over `hit_boxes`, `shells` and `custom_data`, no health visual read yet.
  pub(crate) fn new(hit_boxes: HitBoxCache, shells: ShellCache, custom_data: GameCustomData) -> Self {
    Self {
      hit_boxes,
      shells,
      health_visuals: CreatureVisualConfigs::default(),
      custom_data,
    }
  }

  /// Returns what each visual read gives its creatures' hits, having first read through `configs` each visual of
  /// `bodies` not yet read, the step's door to them: a step passes every body whose visual it is about to weigh, so it
  /// weighs the same whatever was read before. Without configs nothing is read, and no visual changes a hit.
  pub(crate) fn get_health_visuals<'a>(
    &mut self,
    configs: Option<&GameConfigs>,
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

  /// Forgets every entry read as play asked, keeping what each is read through, so the caches hold what a load in a
  /// new process opens with: that opens the save's spawn again and reads its custom data texts and files whole from
  /// the tree, as the start did, so the custom data forgets only the texts it parsed.
  pub fn clear(&mut self) {
    let Self {
      hit_boxes,
      shells,
      health_visuals,
      custom_data,
    } = self;

    hit_boxes.clear();
    shells.clear();
    *health_visuals = CreatureVisualConfigs::default();
    custom_data.clear();
  }
}

impl Debug for GameCaches {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("GameCaches")
      .field("hit_boxes", &self.hit_boxes)
      .field("shells", &self.shells)
      .field("health_visuals", &self.health_visuals.count())
      .finish_non_exhaustive()
  }
}
