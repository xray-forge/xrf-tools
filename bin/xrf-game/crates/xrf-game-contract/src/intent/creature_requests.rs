use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::intent::weapon_command::WeaponCommand;

/// What a creature's controller or a script asks its body to do once, beside the intent, which holds what is held: each
/// part is taken whole by the system that makes it, at its next step. A creature asked nothing has no row.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct CreatureRequests {
  /// Presses of the use key, each acting on what the creature looks at once the press before it is done; counted to
  /// 255, past which a press is lost.
  pub use_presses: u8,
  /// Commands to the firearm in its hands, in the order given.
  pub weapon: Vec<WeaponCommand>,
  /// Items it holds to use, in the order given.
  pub items: Vec<ObjectId>,
  /// Change of velocity in metres a second to leave the ground by, as a jump.
  pub launch: Option<Vec3>,
}

impl CreatureRequests {
  /// Counts one more press of the use key.
  pub fn press_use(&mut self) {
    self.use_presses = self.use_presses.saturating_add(1);
  }

  /// Returns whether nothing is asked.
  pub fn is_empty(&self) -> bool {
    let Self {
      use_presses,
      weapon,
      items,
      launch,
    } = self;

    *use_presses == 0 && weapon.is_empty() && items.is_empty() && launch.is_none()
  }
}
