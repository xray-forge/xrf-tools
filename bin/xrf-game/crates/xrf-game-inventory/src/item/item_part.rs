use xrf_game_objects::ObjectWeapon;

/// Part of a placed item: how it differs from a new one of its definition.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemPart {
  /// Wear from 0 (broken) to 1 (new).
  pub condition: Option<f32>,
  /// Rounds left in an ammo box.
  pub box_rounds: Option<u16>,
  /// Magazine and addons of a weapon.
  pub weapon: Option<ObjectWeapon>,
}
