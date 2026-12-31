use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_throw_charge::WeaponThrowCharge;

/// Throw of a weapon from the hand, as of a grenade. The weapon itself flies, so its entity is a projectile too.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponThrow {
  /// Speed of a throw by the trigger, which leaves as soon as the weapon is ready.
  #[field(min = 0, max = 1000, unit = "metres a second")]
  pub speed: f32,
  /// Throw that is held back by the aim control and flies farther the longer it is held. Without one, the weapon is
  /// thrown by the trigger alone.
  pub charge: Option<WeaponThrowCharge>,
  /// Whether the holder still has the weapon after the throw, so that it never runs out.
  #[field(default = false)]
  pub is_unlimited: bool,
}
