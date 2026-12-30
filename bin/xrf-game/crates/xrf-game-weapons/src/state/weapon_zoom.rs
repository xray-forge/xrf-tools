use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

/// Zoom that the holder set on one sight of the weapon in hand. Any other sight is at its greatest magnification.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, StateSerialize)]
pub struct WeaponZoom {
  /// Scope of the sight; `None` for the weapon's own.
  pub item: Option<ObjectId>,
  /// Steps that the sight is zoomed out by.
  pub steps_out: u8,
}

impl WeaponZoom {
  /// Returns the steps that the sight of the scope `item`, or the weapon's own, is zoomed out by.
  pub fn get_steps_out(&self, item: Option<ObjectId>) -> u8 {
    if self.item == item { self.steps_out } else { 0 }
  }
}
