use xrf_game_combat::ShotAim;
use xrf_game_objects::ObjectId;

use crate::state::weapon_command::WeaponCommand;

/// What a creature's controller asks of the firearm it holds for one tick, as an AI's or a script's decision reaches
/// `CWeapon::Action`: where to aim, and a command, if any. A controller decides it reading the world; the holder takes
/// it before the firearms step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponIntent {
  pub holder: ObjectId,
  pub aim: ShotAim,
  pub command: Option<WeaponCommand>,
}
