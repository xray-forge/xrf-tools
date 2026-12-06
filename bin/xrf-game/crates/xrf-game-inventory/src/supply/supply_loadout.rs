use crate::supply::supply_item::SupplyItem;

/// One line of a `[spawn_loadout]` section, of which an owner gets one at random: an item section and, for a weapon,
/// `boxes` boxes of its ammo type, offered only on the levels the line names (`CSE_ALifeObject::spawn_supplies`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupplyLoadout {
  pub section: String,
  pub boxes: u32,
  /// Index into the weapon's `ammo_class` (`ammo_type=`).
  pub ammo_type: usize,
  /// The line's value when it names levels (`level=`), which offers it only where it holds the owner's level name.
  pub levels: Option<String>,
}

impl SupplyLoadout {
  const AMMO_TYPE_KEY: &'static str = "ammo_type=";
  const LEVEL_KEY: &'static str = "level=";

  /// Reads the line `section = value`: the box count as `[spawn]`'s count, the ammo type after `ammo_type=`, and the
  /// levels where the value names `level=`.
  pub fn of_line(section: &str, value: &str) -> Self {
    Self {
      section: section.to_owned(),
      boxes: SupplyItem::read_count(value),
      ammo_type: SupplyItem::read_after(value, Self::AMMO_TYPE_KEY).map_or(0, |index| index.max(0.0) as usize),
      levels: value.contains(Self::LEVEL_KEY).then(|| value.to_owned()),
    }
  }

  /// Returns whether the line is offered on level `level`: always without `level=`, else where its value holds the
  /// name, as `strstr` matches it.
  pub fn is_offered_on(&self, level: &str) -> bool {
    self.levels.as_ref().is_none_or(|levels| levels.contains(level))
  }
}
