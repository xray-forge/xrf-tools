use xrf_game_archive::Archived;

use crate::origin::save_build::SaveBuild;
use crate::origin::save_difference::SaveDifference;
use crate::origin::save_key_space::SaveKeySpace;
use crate::origin::save_level::SaveLevel;

/// What made a save: the build, the spawn its game started from, the level it stood on and every key of game data it
/// may name. A load compares it with the game's own to say what differed, and proves the loaded digest only when
/// nothing did.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SaveOrigin {
  pub build: SaveBuild,
  /// The spawn the game started from, by name under the tree's `spawns`.
  pub spawn: String,
  pub level: SaveLevel,
  /// Every key space the body names game data by, with all its keys.
  pub key_spaces: Vec<SaveKeySpace>,
}

impl SaveOrigin {
  /// Lists what differs between this save's origin and `current`, the loading game's, in the order a warning shows it:
  /// the build, the spawn, the level, then each key space.
  pub fn compare(&self, current: &Self) -> Vec<SaveDifference> {
    let mut differences: Vec<SaveDifference> = Vec::new();

    if !self.build.is_same_source(&current.build) {
      differences.push(SaveDifference::Build {
        saved: self.build.clone(),
        current: current.build.clone(),
      });
    }

    if self.spawn != current.spawn {
      differences.push(SaveDifference::Spawn {
        saved: self.spawn.clone(),
        current: current.spawn.clone(),
      });
    }

    if self.level != current.level {
      differences.push(SaveDifference::Level {
        saved: self.level.clone(),
        current: current.level.clone(),
      });
    }

    for saved in &self.key_spaces {
      let found: Option<&SaveKeySpace> = current.key_spaces.iter().find(|space| space.name == saved.name);
      let missing: Vec<String> = saved.find_missing(found);
      let added: usize = found.map_or(0, |found| found.find_missing(Some(saved)).len());

      if !missing.is_empty() || added > 0 {
        differences.push(SaveDifference::KeySpace {
          name: saved.name.clone(),
          missing,
          added,
        });
      }
    }

    differences
  }

  /// Whether a load may prove its digest against the save's: the same source built clean, the same spawn, level and
  /// keys. A build with uncommitted changes proves nothing, as two of one commit may differ.
  pub fn is_provable_by(&self, current: &Self) -> bool {
    !self.build.is_dirty && !current.build.is_dirty && self.compare(current).is_empty()
  }
}
