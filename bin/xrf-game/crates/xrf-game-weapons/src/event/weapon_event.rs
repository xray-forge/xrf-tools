use xrf_game_objects::{EntityName, ObjectId};

use crate::event::weapon_event_kind::WeaponEventKind;

/// Action of a firearm in a step, with the weapon and its holder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeaponEvent {
  pub weapon: ObjectId,
  pub owner: ObjectId,
  /// Entity of the weapon, which names its sounds.
  pub entity: EntityName,
  pub kind: WeaponEventKind,
}
