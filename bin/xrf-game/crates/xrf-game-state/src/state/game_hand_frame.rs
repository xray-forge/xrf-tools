use std::sync::Arc;

use xrf_game_inventory::ItemAppearance;
use xrf_game_weapons::{ActiveSight, WeaponConfigKey, WeaponHand};

/// Player's drawn weapon in a frame: its state and motion for the first-person hands, and its dispersion for the
/// crosshair. The rounds are in the subscribed `GameWeaponModel`.
#[derive(Clone, Debug, PartialEq)]
pub struct GameHandFrame {
  pub hand: WeaponHand,
  /// Attack that the weapon is in, which names its hud and its muzzle's effects.
  pub config: WeaponConfigKey,
  /// Appearance of the firearm's model by what is fitted to it, in the first person too; `None` for one that always
  /// looks the same.
  pub appearance: Option<Arc<ItemAppearance>>,
  /// Microseconds of loop time stepped by the weapons system, the clock of the motion's start and end.
  pub now: u64,
  /// Dispersion of the player's shots in radians, which opens the crosshair.
  pub dispersion: f32,
  /// Sight of the firearm, aimed through or not; `None` for one that has none.
  pub sight: Option<ActiveSight>,
  /// Charge of a throw that is held back, from 0 to 1; `None` without one.
  pub throw_charge: Option<f32>,
}
