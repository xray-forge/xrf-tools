use serde::Serialize;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::supply::supply_item::SupplyItem;
use crate::supply::supply_loadout::SupplyLoadout;

/// Supplies in one text, the custom data of an object or the `<supplies>` of a character.
///
/// An owner gets one line of each loadout section (`[spawn_loadout]`, `[spawn_loadout2]` and later), then the `[spawn]`
/// lines. The text may also hold back the supplies of the owner's character (`[dont_spawn_character_supplies]`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SupplyList {
  pub loadouts: Vec<Vec<SupplyLoadout>>,
  pub items: Vec<SupplyItem>,
  pub is_character_skipped: bool,
}

impl SupplyList {
  const LOADOUT_SECTION: &'static str = "spawn_loadout";
  const SPAWN_SECTION: &'static str = "spawn";
  const NO_CHARACTER_SECTION: &'static str = "dont_spawn_character_supplies";

  /// Creates a list of `items` alone.
  pub(crate) fn of_items(items: Vec<SupplyItem>) -> Self {
    Self {
      items,
      ..Self::default()
    }
  }

  /// Reads the supplies of `file`: the numbered loadout sections until one is missing, then `[spawn]`. Lines keep the
  /// order of X-Ray's `r_line`.
  pub fn read(file: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let mut loadouts: Vec<Vec<SupplyLoadout>> = Vec::new();

    // The sections are `spawn_loadout`, `spawn_loadout2`, `spawn_loadout3` and so on.
    for index in 1_u32.. {
      let name: String = match index {
        1 => String::from(Self::LOADOUT_SECTION),
        _ => format!("{}{index}", Self::LOADOUT_SECTION),
      };
      let Some(section) = file.read_section(&name, issues) else {
        break;
      };

      loadouts.push(Self::read_lines(&section, SupplyLoadout::of_line));
    }

    Self {
      loadouts,
      items: file
        .read_section(Self::SPAWN_SECTION, issues)
        .map(|section| Self::read_lines(&section, SupplyItem::of_line))
        .unwrap_or_default(),
      is_character_skipped: file.has_section(Self::NO_CHARACTER_SECTION),
    }
  }

  /// Returns whether the text gives no supplies.
  pub fn is_empty(&self) -> bool {
    self.loadouts.is_empty() && self.items.is_empty()
  }

  /// Reads every line of `section` with `read`.
  fn read_lines<T>(section: &ConfigReader<'_, '_>, read: fn(&str, &str) -> T) -> Vec<T> {
    section
      .get_keys()
      .into_iter()
      .map(|key| read(key, section.get_text(key).unwrap_or_default()))
      .collect()
  }
}
