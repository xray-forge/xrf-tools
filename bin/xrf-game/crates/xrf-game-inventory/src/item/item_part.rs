use xrf_game_definition::Definition;
use xrf_game_objects::ObjectWeapon;

use crate::item::item_addon::ItemAddon;

/// How a placed item differs from a new one of its definition.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct ItemPart {
  /// Wear from 0 (broken) to 1; new without one.
  #[field(min = 0, max = 1)]
  pub condition: Option<f32>,
  /// Rounds left in an ammo box, full without a number, or loaded in a weapon, empty without one.
  pub rounds: Option<u16>,
  /// Addons on a weapon.
  pub addons: Vec<ItemAddon>,
}

impl ItemPart {
  /// Creates the row of a weapon, loaded with its first ammo type.
  pub(crate) fn create_weapon(&self) -> ObjectWeapon {
    ObjectWeapon {
      rounds: self.rounds.unwrap_or(ObjectWeapon::NEW.rounds),
      addon_flags: self.addons.iter().fold(ObjectWeapon::NEW.addon_flags, |flags, addon| {
        flags | addon.get_kind().get_flag()
      }),
      ..ObjectWeapon::NEW
    }
  }
}
