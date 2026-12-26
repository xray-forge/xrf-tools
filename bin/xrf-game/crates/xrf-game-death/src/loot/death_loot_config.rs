use serde::Serialize;
use xrf_collections::{BTreeSet, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_contract::Difficulty;

use crate::loot::death_drop::DeathDrop;
use crate::loot::drop_count::DropCount;

/// Death loot's rules from `managers\drop_manager.ltx` and the files it includes, as xrf-engine's `DropConfig` reads
/// them: the items a death keeps, the ammo sections, the items a held weapon lets drop, the drops of each community,
/// the multipliers of each level and the count bounds of each difficulty. Any other section of numbers is a community's
/// drops or a level's multipliers by the name it is asked under, as `DropManager` asks it; a tree without the file
/// keeps every inventory as it was and drops nothing.
#[derive(Clone, Debug, Default, Serialize)]
pub struct DeathLootConfig {
  /// Items never released nor worn (`[keep_items]`); a body holding one is never released either.
  kept: BTreeSet<String>,
  /// Ammo sections (`[ammo_sections]`), dropped as rounds in one draw rather than item by item.
  ammo: BTreeSet<String>,
  /// Items that drop only beside a held one of their sections (`[item_dependence]`).
  dependencies: HashMap<String, Vec<String>>,
  /// Every section of numbers read as drops, in key order.
  drops: HashMap<String, Vec<DeathDrop>>,
  /// Every section of numbers read as multipliers.
  multipliers: HashMap<String, HashMap<String, f32>>,
  /// Count bounds by difficulty index (`item_count_<difficulty>`).
  counts: HashMap<usize, HashMap<String, DropCount>>,
}

impl DeathLootConfig {
  /// The config's path under `configs`.
  pub const FILE: &'static str = "managers\\drop_manager.ltx";

  const KEPT_SECTION: &'static str = "keep_items";
  const AMMO_SECTION: &'static str = "ammo_sections";
  const DEPENDENCY_SECTION: &'static str = "item_dependence";
  const COUNT_PREFIX: &'static str = "item_count_";

  /// Multipliers of a level naming no section of its own.
  const DEFAULT_LEVEL: &'static str = "default";

  /// Reads `file`'s sections, each mistyped line an issue in `issues` and skipped.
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

  /// Whether `section` is never released nor worn by a death.
  pub fn is_kept(&self, section: &str) -> bool {
    self.kept.contains(section)
  }

  /// Whether `section` drops as rounds.
  pub fn is_ammo(&self, section: &str) -> bool {
    self.ammo.contains(section)
  }

  /// Returns the sections one of which a body must hold for `section` to drop; `None` for an item that always may.
  pub fn get_dependencies(&self, section: &str) -> Option<&[String]> {
    self.dependencies.get(section).map(Vec::as_slice)
  }

  /// Returns what dead of `community` may drop, in key order; none for a community the config names nothing for.
  pub fn get_drops(&self, community: &str) -> &[DeathDrop] {
    self.drops.get(community).map_or(&[], Vec::as_slice)
  }

  /// Returns how many of `section` a drop makes at `difficulty` on `level`: the bounds `item_count_<index>` gives at
  /// the difficulty's index by the level's multiplier, the `default` section's for a level naming none, and 0 for an
  /// item its level's section leaves out, as `readIniDropCountByLevel` builds them. `None` for an item the difficulty
  /// has no count for.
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

  /// Returns how many items `[keep_items]` names.
  pub fn count_kept(&self) -> usize {
    self.kept.len()
  }

  /// Returns how many sections of numbers name communities' drops or levels' multipliers.
  pub fn count_sections(&self) -> usize {
    self.drops.len()
  }

  /// Returns how many difficulties have counts.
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

  /// Reads a difficulty's count bounds, `min` or `min, max`.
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
