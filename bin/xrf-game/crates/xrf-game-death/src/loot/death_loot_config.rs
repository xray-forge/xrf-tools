use serde::Serialize;
use xrf_collections::{BTreeSet, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_contract::Difficulty;

use crate::loot::death_drop::DeathDrop;
use crate::loot::drop_count::DropCount;

/// Loot rules from `managers\drop_manager.ltx` and the files it includes, as xrf-engine's `DropConfig` reads them.
///
/// A section of numbers without a fixed role holds the drops of a community or the multipliers of a level, by the name
/// it is looked up under. A tree without the file keeps every inventory unchanged and drops nothing.
#[derive(Clone, Debug, Default, Serialize)]
pub struct DeathLootConfig {
  /// Items that are never released (`[keep_items]`). A body that holds one is never released either.
  kept: BTreeSet<String>,
  /// Ammo sections (`[ammo_sections]`), dropped as rounds in one draw and not item by item.
  ammo: BTreeSet<String>,
  /// Items that drop only while the body holds an item of the listed sections (`[item_dependence]`).
  dependencies: HashMap<String, Vec<String>>,
  /// Every section of numbers read as drops, in key order.
  drops: HashMap<String, Vec<DeathDrop>>,
  /// Every section of numbers read as multipliers.
  multipliers: HashMap<String, HashMap<String, f32>>,
  /// Count bounds by difficulty index (`item_count_<difficulty>`).
  counts: HashMap<usize, HashMap<String, DropCount>>,
}

impl DeathLootConfig {
  /// Path of the config under `configs`.
  pub const FILE: &'static str = "managers\\drop_manager.ltx";

  const KEPT_SECTION: &'static str = "keep_items";
  const AMMO_SECTION: &'static str = "ammo_sections";
  const DEPENDENCY_SECTION: &'static str = "item_dependence";
  const COUNT_PREFIX: &'static str = "item_count_";

  /// Multipliers for a level without its own section.
  const DEFAULT_LEVEL: &'static str = "default";

  /// Reads the sections of `file`. Each mistyped line adds an issue and is skipped.
  pub fn read(file: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let mut config: Self = Self::default();
    let names: Vec<&str> = file.get_section_names().collect();

    for name in names {
      let Some(mut section) = file.read_section(name, issues) else {
        continue;
      };

      match name {
        Self::KEPT_SECTION => config.kept.extend(section.get_keys().into_iter().map(String::from)),
        Self::AMMO_SECTION => config.ammo.extend(section.get_keys().into_iter().map(String::from)),
        Self::DEPENDENCY_SECTION => {
          for key in section.get_keys() {
            config.dependencies.insert(String::from(key), section.read_names(key));
          }
        }
        _ => match name.strip_prefix(Self::COUNT_PREFIX).map(str::parse::<usize>) {
          Some(Ok(difficulty)) => {
            config.counts.insert(difficulty, Self::read_counts(&mut section));
          }
          Some(Err(_)) => section.push_issue("names no difficulty index"),
          None => config.read_numbers(&mut section),
        },
      }
    }

    config
  }

  /// Returns whether `[keep_items]` names `section`.
  pub fn is_kept(&self, section: &str) -> bool {
    self.kept.contains(section)
  }

  /// Returns whether `section` drops as rounds.
  pub fn is_ammo(&self, section: &str) -> bool {
    self.ammo.contains(section)
  }

  /// Returns the sections of which a body must hold one for `section` to drop, or `None` for an item that may always
  /// drop.
  pub fn get_dependencies(&self, section: &str) -> Option<&[String]> {
    self.dependencies.get(section).map(Vec::as_slice)
  }

  /// Returns the possible drops of `community` in key order. The list is empty for a community without a section.
  pub fn get_drops(&self, community: &str) -> &[DeathDrop] {
    self.drops.get(community).map_or(&[], Vec::as_slice)
  }

  /// Returns the count of `section` that a drop makes at `difficulty` on `level`, or `None` for an item without a count
  /// at that difficulty (`readIniDropCountByLevel`).
  ///
  /// The bounds of `item_count_<index>` are multiplied by the level's value, or by that of the `default` section for a
  /// level without one. An item missing from the level's section has a count of 0.
  pub fn find_count(&self, difficulty: Difficulty, level: &str, section: &str) -> Option<DropCount> {
    let count: &DropCount = self.counts.get(&difficulty.get_index())?.get(section)?;
    let multiplier: f32 = self
      .multipliers
      .get(level)
      .or_else(|| self.multipliers.get(Self::DEFAULT_LEVEL))
      .and_then(|multipliers| multipliers.get(section))
      .copied()
      .unwrap_or(0.0);

    Some(DropCount {
      min: count.min * multiplier,
      max: count.max * multiplier,
    })
  }

  /// Returns the number of items in `[keep_items]`.
  pub fn count_kept(&self) -> usize {
    self.kept.len()
  }

  /// Returns the number of sections with drops or multipliers.
  pub fn count_sections(&self) -> usize {
    self.drops.len()
  }

  /// Returns the number of difficulties with counts.
  pub fn count_difficulties(&self) -> usize {
    self.counts.len()
  }

  /// Reads a section of numbers as both drops and multipliers.
  fn read_numbers(&mut self, section: &mut ConfigReader<'_, '_>) {
    let mut drops: Vec<DeathDrop> = Vec::new();
    let mut multipliers: HashMap<String, f32> = HashMap::default();

    for key in section.get_keys() {
      let Some(value) = section.read::<f32>(key) else {
        continue;
      };

      drops.push(DeathDrop {
        section: String::from(key),
        chance: value,
      });
      multipliers.insert(String::from(key), value);
    }

    self.drops.insert(String::from(section.get_name()), drops);
    self.multipliers.insert(String::from(section.get_name()), multipliers);
  }

  /// Reads the count bounds of a difficulty, `min` or `min, max`.
  fn read_counts(section: &mut ConfigReader<'_, '_>) -> HashMap<String, DropCount> {
    let mut counts: HashMap<String, DropCount> = HashMap::default();

    for key in section.get_keys() {
      let text: &str = section.get_text(key).unwrap_or_default();
      let bounds: Vec<Option<f32>> = text.split(',').map(|part| part.trim().parse::<f32>().ok()).collect();

      match bounds.as_slice() {
        [Some(min)] => {
          counts.insert(String::from(key), DropCount { min: *min, max: *min });
        }
        [Some(min), Some(max)] => {
          counts.insert(String::from(key), DropCount { min: *min, max: *max });
        }
        _ => section.push_key(key, format!("'{text}' is no count, nor two")),
      }
    }

    counts
  }
}
