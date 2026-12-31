use serde::Serialize;
use xrf_game_contract::{StrikeHit, StrikeReach};
use xrf_game_definition::Definition;

/// Strike with the weapon in the hands, as with a knife or a rifle's butt. It hits what is before the holder's eye.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponStrike {
  /// Hit on the first target.
  pub hit: StrikeHit,
  /// Space where the strike hits, seen from the eye along the aim.
  pub reach: StrikeReach,
  /// Most creatures that one strike hits.
  #[field(default = 1, min = 1)]
  pub max_targets: u8,
  /// Share of the hit that each further target takes of the one before it.
  #[field(default = 1.0, min = 0, max = 1)]
  pub next_target_share: f32,
}
