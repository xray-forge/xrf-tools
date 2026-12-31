use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::combat::hit_request::HitRequest;
use crate::intent::weapon_command::WeaponCommand;

/// One-shot requests of a controller or a script to a creature's body.
///
/// The system that handles a part takes all of it at its next step. A creature without requests has no row.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct CreatureRequests {
  /// Presses of the use key, each acting on what the creature looks at after the press before it. The count stops at
  /// 255, and further presses are lost.
  pub use_presses: u8,
  /// Commands to the weapon in hand, in the order given.
  pub weapon: Vec<WeaponCommand>,
  /// Item it holds to take in hand, moved to a slot first when it is in none.
  pub equip: Option<ObjectId>,
  /// Items to use from its inventory, in the order given.
  pub items: Vec<ObjectId>,
  /// Change of velocity in metres a second to leave the ground with, as for a jump.
  pub launch: Option<Vec3>,
  /// Change of velocity in metres a second to fall limp with, as for a blow that knocks the creature down.
  pub knockdown: Option<Vec3>,
  /// Whether to stagger, as after enough hits.
  pub stagger: bool,
  /// Hits to take, in the order given.
  pub hits: Vec<HitRequest>,
}

impl CreatureRequests {
  /// Adds one press of the use key.
  pub fn press_use(&mut self) {
    self.use_presses = self.use_presses.saturating_add(1);
  }

  /// Adds `change` to the change of velocity it leaves the ground with.
  pub fn add_launch(&mut self, change: Vec3) {
    self.launch = Some(self.launch.unwrap_or_default() + change);
  }

  /// Returns whether there are no requests.
  pub fn is_empty(&self) -> bool {
    let Self {
      use_presses,
      weapon,
      equip,
      items,
      launch,
      knockdown,
      stagger,
      hits,
    } = self;

    *use_presses == 0
      && weapon.is_empty()
      && equip.is_none()
      && items.is_empty()
      && launch.is_none()
      && knockdown.is_none()
      && !stagger
      && hits.is_empty()
  }
}
