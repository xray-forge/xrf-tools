use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectWeapon;

/// Differences of a placed item from a new one of its definition.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct ItemPart {
  /// Wear from 0 (broken) to 1; new without one.
  #[field(min = 0, max = 1)]
  pub condition: Option<f32>,
  /// Rounds left in an ammo box, full without a number, or loaded in a weapon, empty without one.
  pub rounds: Option<u16>,
  /// Entities of the items in its own slots, each a new one: `fitted = wpn_addon_scope`.
  pub fitted: Vec<DefinitionReference<EntityKind>>,
}

impl ItemPart {
  /// Creates the row of a weapon, loaded with its first ammo type.
  pub(crate) fn create_weapon(&self) -> ObjectWeapon {
    ObjectWeapon {
      rounds: self.rounds.unwrap_or(ObjectWeapon::NEW.rounds),
      ..ObjectWeapon::NEW
    }
  }
}
