use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::supply::supply_item::SupplyItem;
use crate::supply::supply_loadout::SupplyLoadout;

/// What one supply text gives an owner, a custom data's or a character's `<supplies>`: the `[spawn_loadout]`,
/// `[spawn_loadout2]` and later sections, one line of each picked, then the `[spawn]` lines, and whether the text
/// keeps its owner's character supplies back (`[dont_spawn_character_supplies]`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SupplyList {
  pub loadouts: Vec<Vec<SupplyLoadout>>,
  pub items: Vec<SupplyItem>,
  pub is_character_skipped: bool,
}

impl SupplyList {
  const LOADOUT_SECTION: &'static str = "spawn_loadout";
  const SPAWN_SECTION: &'static str = "spawn";
  const NO_CHARACTER_SECTION: &'static str = "dont_spawn_character_supplies";

  /// Reads `file`'s supplies: loadout sections while each numbered one exists, then `[spawn]`, lines in `r_line`
  /// order.
  pub fn read(file: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let mut loadouts: Vec<Vec<SupplyLoadout>> = Vec::new();

    // `spawn_loadout`, then `spawn_loadout2`, `spawn_loadout3` and on until one is missing.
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

  /// Returns whether the text gives nothing.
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
