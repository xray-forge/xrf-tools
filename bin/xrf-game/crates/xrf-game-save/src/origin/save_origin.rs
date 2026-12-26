use xrf_game_archive::Archived;

use crate::origin::save_build::SaveBuild;
use crate::origin::save_difference::SaveDifference;
use crate::origin::save_key_space::SaveKeySpace;
use crate::origin::save_level::SaveLevel;

/// Origin of a save: its build, spawn, level and every game data key it may name.
///
/// A load compares it with the running game's to report differences, and checks the loaded digest only when there are
/// none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SaveOrigin {
  pub build: SaveBuild,
  /// Name of the starting spawn, under the tree's `spawns`.
  pub spawn: String,
  pub level: SaveLevel,
  /// Key spaces the body refers to, with all their keys.
  pub key_spaces: Vec<SaveKeySpace>,
}

impl SaveOrigin {
  /// Lists the differences from `current`, the loading game's origin: the build, the spawn, the level, then each key
  /// space.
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

  /// Returns whether a load must reproduce the save's digest: both builds are clean, and no difference is found.
  ///
  /// Two builds of one commit with uncommitted changes may differ, so they prove nothing.
  pub fn is_provable_by(&self, current: &Self) -> bool {
    !self.build.is_dirty && !current.build.is_dirty && self.compare(current).is_empty()
  }
}
