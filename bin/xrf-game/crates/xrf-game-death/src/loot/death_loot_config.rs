use serde::Serialize;
use xrf_collections::{BTreeSet, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_objects::EntityName;

use crate::loot::death_drop::DeathDrop;

/// Loot rules from `managers\drop_manager.ltx` and the files it includes, as xrf-engine's `DropConfig` reads them.
///
/// A section of numbers without a fixed role holds the drops of a community or the multipliers of a level, by the name
/// it is looked up under. A tree without the file keeps every inventory unchanged and drops nothing.
#[derive(Clone, Debug, Default, Serialize)]
pub struct DeathLootConfig {
  /// Items that are never released (`[keep_items]`). A body that holds one is never released either.
  kept: BTreeSet<EntityName>,
  /// Ammo (`[ammo_sections]`), dropped as rounds in one draw and not item by item.
  ammo: BTreeSet<EntityName>,
  /// Items that drop only while the body holds one of the listed items (`[item_dependence]`).
  dependencies: HashMap<EntityName, Vec<EntityName>>,
  /// Every section of numbers read as drops, in key order.
  drops: HashMap<String, Vec<DeathDrop>>,
  /// Every section of numbers read as multipliers.
  multipliers: HashMap<String, HashMap<EntityName, f32>>,
}

impl DeathLootConfig {
  /// Path of the config under `configs`.
  pub const FILE: &'static str = "managers\\drop_manager.ltx";

  const KEPT_SECTION: &'static str = "keep_items";
  const AMMO_SECTION: &'static str = "ammo_sections";
  const DEPENDENCY_SECTION: &'static str = "item_dependence";

  /// Start of the names of the sections that count drops, which definitions do here (`LootCountsDefinition`).
  const COUNT_PREFIX: &'static str = "item_count_";

  /// Multipliers for a level without its own section.
  const DEFAULT_LEVEL: &'static str = "default";

  /// Reads the sections of `file`. Each mistyped line adds an issue and is skipped.
  pub fn read(file: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let mut config: Self = Self::default();
    let names: Vec<&str> = file.get_section_names().collect();

    for name in names.into_iter().filter(|name| !name.starts_with(Self::COUNT_PREFIX)) {
      let Some(mut section) = file.read_section(name, issues) else {
        continue;
      };

      match name {
        Self::KEPT_SECTION => config
          .kept
          .extend(section.get_keys().into_iter().map(EntityName::of_section)),
        Self::AMMO_SECTION => config
          .ammo
          .extend(section.get_keys().into_iter().map(EntityName::of_section)),
        Self::DEPENDENCY_SECTION => {
          for key in section.get_keys() {
            config.dependencies.insert(
              EntityName::of_section(key),
              section
                .read_names(key)
                .iter()
                .map(|name| EntityName::of_section(name))
                .collect(),
            );
          }
        }
        _ => config.read_numbers(&mut section),
      }
    }

    config
  }

  /// Returns whether `[keep_items]` names `entity`.
  pub fn is_kept(&self, entity: &EntityName) -> bool {
    self.kept.contains(entity)
  }

  /// Returns whether `entity` drops as rounds.
  pub fn is_ammo(&self, entity: &EntityName) -> bool {
    self.ammo.contains(entity)
  }

  /// Returns the entities of which a body must hold one for `entity` to drop, or `None` for an item that may always
  /// drop.
  pub fn get_dependencies(&self, entity: &EntityName) -> Option<&[EntityName]> {
    self.dependencies.get(entity).map(Vec::as_slice)
  }

  /// Returns the possible drops of `community` in key order. The list is empty for a community without a section.
  pub fn get_drops(&self, community: &str) -> &[DeathDrop] {
    self.drops.get(community).map_or(&[], Vec::as_slice)
  }

  /// Returns the multiplier of the count of `entity` on `level`, that of the `default` section for a level without one.
  /// An item missing from the level's section has 0 (`readIniDropCountByLevel`).
  pub fn get_multiplier(&self, level: &str, entity: &EntityName) -> f32 {
    self
      .multipliers
      .get(level)
      .or_else(|| self.multipliers.get(Self::DEFAULT_LEVEL))
      .and_then(|multipliers| multipliers.get(entity))
      .copied()
      .unwrap_or(0.0)
  }

  /// Returns the number of items in `[keep_items]`.
  pub fn count_kept(&self) -> usize {
    self.kept.len()
  }

  /// Returns the number of sections with drops or multipliers.
  pub fn count_sections(&self) -> usize {
    self.drops.len()
  }

  /// Reads a section of numbers as both drops and multipliers.
  fn read_numbers(&mut self, section: &mut ConfigReader<'_, '_>) {
    let mut drops: Vec<DeathDrop> = Vec::new();
    let mut multipliers: HashMap<EntityName, f32> = HashMap::default();

    for key in section.get_keys() {
      let Some(value) = section.read::<f32>(key) else {
        continue;
      };

      drops.push(DeathDrop {
        entity: EntityName::of_section(key),
        chance: value,
      });
      multipliers.insert(EntityName::of_section(key), value);
    }

    self.drops.insert(String::from(section.get_name()), drops);
    self.multipliers.insert(String::from(section.get_name()), multipliers);
  }
}
