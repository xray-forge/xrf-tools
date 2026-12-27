use xrf_game_serialization::StateSerialize;

use crate::header::save_moment::SaveMoment;
use crate::header::save_part::SavePart;
use crate::header::save_player::SavePlayer;
use crate::origin::save_origin::SaveOrigin;

/// Description of a save, read without its body.
///
/// It is serialized by name like the state, so a later build reads an older header and skips unknown fields.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct SaveHeader {
  /// Name the player gave the save; empty for a save listed by its slot.
  pub name: String,
  /// Build, spawn, level and game data the save was made with, compared on a load.
  #[state(required)]
  pub origin: SaveOrigin,
  #[state(required)]
  pub moment: SaveMoment,
  pub player: SavePlayer,
  /// Seed of the game's random draws.
  pub seed: u64,
  /// Parts of the body, each with a version.
  pub parts: Vec<SavePart>,
  /// Ids of the migrations already applied to the body, so a load applies each once.
  pub migrations: Vec<String>,
  /// State digest at the snapshot, which a load by the same build and data must reproduce.
  #[state(required)]
  pub digest: u64,
}
