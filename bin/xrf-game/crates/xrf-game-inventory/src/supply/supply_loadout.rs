use serde::Serialize;
use xrf_game_objects::EntityName;

use crate::supply::supply_item::SupplyItem;

/// Line of a `[spawn_loadout]` section, of which an owner gets one at random: an item and, for a weapon,
/// `boxes` boxes of its ammo type (`CSE_ALifeObject::spawn_supplies`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SupplyLoadout {
  pub entity: EntityName,
  pub boxes: u32,
  /// Index into the weapon's `ammo_class` (`ammo_type=`).
  pub ammo_type: usize,
  /// Whole value of a line that limits its levels (`level=`). The line is offered where the value contains the level's
  /// name.
  pub levels: Option<String>,
}

impl SupplyLoadout {
  const AMMO_TYPE_KEY: &'static str = "ammo_type=";
  const LEVEL_KEY: &'static str = "level=";

  /// Reads the line `key = value`: the box count as for `[spawn]`, the ammo type after `ammo_type=`, and the levels
  /// where the value has `level=`.
  pub fn of_line(key: &str, value: &str) -> Self {
    Self {
      entity: EntityName::of_section(key),
      boxes: SupplyItem::read_count(value),
      ammo_type: SupplyItem::read_after(value, Self::AMMO_TYPE_KEY).map_or(0, |index| index.max(0.0) as usize),
      levels: value.contains(Self::LEVEL_KEY).then(|| value.to_owned()),
    }
  }

  /// Returns whether the line is offered on `level`. A line without `level=` always is. Otherwise its value must
  /// contain the name, as C's `strstr` matches it.
  pub fn is_offered_on(&self, level: &str) -> bool {
    self.levels.as_ref().is_none_or(|levels| levels.contains(level))
  }
}
