use xrf_game_objects::ObjectId;

use crate::event::weapon_event_kind::WeaponEventKind;

/// One thing a firearm did in a step, with the weapon and who holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeaponEvent {
  pub weapon: ObjectId,
  pub owner: ObjectId,
  /// The weapon's section, which names its sounds.
  pub section: String,
  pub kind: WeaponEventKind,
}
