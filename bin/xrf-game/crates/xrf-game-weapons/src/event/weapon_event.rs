use xrf_game_objects::ObjectId;

use crate::config::weapon_config_key::WeaponConfigKey;
use crate::event::weapon_event_kind::WeaponEventKind;

/// Action of a firearm in a step, with the weapon and its holder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeaponEvent {
  pub weapon: ObjectId,
  pub owner: ObjectId,
  /// Attack of the weapon that it is an action of, which names its sounds.
  pub config: WeaponConfigKey,
  pub kind: WeaponEventKind,
}
