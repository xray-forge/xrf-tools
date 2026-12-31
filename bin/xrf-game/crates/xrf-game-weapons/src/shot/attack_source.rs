/// Source that changes a value of a shot or a strike after the attributes of the weapon, in the order they apply.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttackSource {
  /// Round that is fired.
  Round,
  /// Weapon, for a value that the round gives.
  Weapon,
  /// Wear of the weapon.
  Wear,
  /// Holder: its stance, movement and aim.
  Holder,
  /// Damage dealt that the game sets for the holder, as by a difficulty.
  DamageDealt,
}
