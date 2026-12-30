use xrf_game_objects::ObjectId;

use crate::definition::weapon_sight::WeaponSight;

/// Sight that the holder of a drawn firearm aims through, or would.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActiveSight {
  pub sight: WeaponSight,
  /// Scope that it belongs to; `None` for the firearm's own.
  pub item: Option<ObjectId>,
  /// Magnification at the holder's zoom step.
  pub magnification: f32,
  /// Seconds that the hands take to raise the firearm to it.
  pub raise_time: f32,
}
