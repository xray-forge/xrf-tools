use xrf_game_archive::Archived;

use crate::header::save_moment::SaveMoment;
use crate::header::save_part::SavePart;
use crate::header::save_player::SavePlayer;
use crate::origin::save_origin::SaveOrigin;

/// What a save says of itself before its body is read: the name the player gave it, what made it, when, the player's
/// summary for a list of saves, the parts its body holds and the state digest at the snapshot. Archived by name like the state, so a later build
/// reads an older header and skips fields it no longer knows.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct SaveHeader {
  /// The name the player gave it, which lists and finds it; empty in a save that has none, listed by its slot.
  pub name: String,
  /// The build, spawn, level and game data the save was made with, compared at a load.
  #[archived(required)]
  pub origin: SaveOrigin,
  #[archived(required)]
  pub moment: SaveMoment,
  pub player: SavePlayer,
  /// The game's seed, which the save's draws continue from.
  pub seed: u64,
  /// Each part the body holds, with the version its meaning was written at.
  pub parts: Vec<SavePart>,
  /// The migrations already applied to the body, by id, so a load applies each once.
  pub migrations: Vec<String>,
  /// The state digest at the snapshot, which a load by the same build and data must reach again.
  #[archived(required)]
  pub digest: u64,
}
