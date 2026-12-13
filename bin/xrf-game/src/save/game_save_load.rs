use xrf_error::{XrfError, XrfResult};
use xrf_game_objects::StateReadNote;
use xrf_game_save::{SaveDifference, SaveHeader, SaveLevel, SaveOrigin};

use crate::record::game_state_digest::GameStateDigest;
use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_proof::GameSaveProof;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

/// A save's body put in place of the game's state: read with the game's key tables and hitbox sets, its origin compared
/// with the game's, its digest proven where nothing differed, then loaded between ticks.
#[derive(Debug)]
pub(crate) struct GameSaveLoad {
  /// How the save's origin differs from the game's, as warnings.
  pub differences: Vec<SaveDifference>,
  /// What the tolerant read skipped, defaulted or dropped.
  pub notes: Vec<StateReadNote>,
  /// What the digest says of the state read.
  pub proof: GameSaveProof,
}

impl GameSaveLoad {
  /// Loads the save of `header` and decompressed `body` into `state`, which stands on level `level` of a session of
  /// `context`. The state is replaced only once the body read and, for a save the game can prove, read back to the
  /// digest it was written at; any other save's digest is told, kept or parted, and refuses nothing. The state put in
  /// place is digested again, and parts the proof where it is not what was read.
  ///
  /// # Errors
  ///
  /// Returns an error, with the state as it was, when the body does not read, a provable save reads back to another
  /// digest, or the save stands on another level of the game graph; and when the physics world refuses an actor.
  pub(crate) fn apply(
    state: &mut GameState,
    header: &SaveHeader,
    body: &[u8],
    context: &GameSaveContext,
    level: &str,
  ) -> XrfResult<Self> {
    let current: SaveOrigin = context.create_origin(SaveLevel {
      name: level.to_owned(),
      identity: state.level.identity,
    });
    let differences: Vec<SaveDifference> = header.origin.compare(&current);
    let is_provable: bool = header.origin.is_provable_by(&current);
    let (saved, notes): (GameSaved, Vec<StateReadNote>) = {
      let (keys, hit_boxes) = state.static_data.get_state_reading();

      GameSaved::decode(body, &keys, hit_boxes)?
    };

    let digest: GameStateDigest = GameStateDigest::of_saved(header.moment.tick, &saved);
    let mut proof: GameSaveProof = match (is_provable, digest.get_value() == header.digest) {
      (true, true) => GameSaveProof::Proven,
      (true, false) => {
        return Err(XrfError::invalid(format!(
          "The save reads back to digest {:016x} where it was written at {:016x}: its state did not read back whole",
          digest.get_value(),
          header.digest
        )));
      }
      (false, true) => GameSaveProof::Kept,
      (false, false) => GameSaveProof::Parted,
    };

    state.load_saved(saved)?;

    // What the load put in place must digest as what it read: a load that rebuilds a saved part otherwise proves
    // nothing of the game played on, so it is told and the proof parts.
    let loaded: GameStateDigest = GameStateDigest::of(header.moment.tick, state);

    if loaded != digest {
      log::error!(
        "The load put in place a state digesting {loaded} where the save read back to {digest}: the load changed a part \
         it read"
      );
      proof = GameSaveProof::Parted;
    }

    Ok(Self {
      differences,
      notes,
      proof,
    })
  }
}
