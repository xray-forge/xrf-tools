use xrf_game_objects::ObjectId;

use crate::combat::shot_aim::ShotAim;
use crate::combat::strike_hit::StrikeHit;
use crate::combat::strike_reach::StrikeReach;

/// Strike with a weapon at the moment it lands, before it is known whom it hits.
#[derive(Clone, Debug, PartialEq)]
pub struct Strike {
  /// Creature holding the weapon, the owner of the hits.
  pub striker: ObjectId,
  /// Item that strikes: the weapon, or an attachment on it.
  pub weapon: ObjectId,
  pub aim: ShotAim,
  /// Space that it reaches from the origin of the aim.
  pub reach: StrikeReach,
  /// Hit on the first target.
  pub hit: StrikeHit,
  /// Most creatures that it hits.
  pub max_targets: u8,
  /// Share of the hit that each further target takes of the one before it.
  pub next_target_share: f32,
}
