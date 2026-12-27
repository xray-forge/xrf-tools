use xrf_error::{XrfError, XrfResult};
use xrf_game_save::{SaveDifference, SaveHeader, SaveLevel, SaveOrigin};
use xrf_game_serialization::{StateKeyChanges, StateReadNote};
use xrf_game_state::{GameSaved, GameState, GameStateDigest};

use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_proof::GameSaveProof;

/// Result of loading a save into the game's state.
#[derive(Debug)]
pub(crate) struct GameSaveLoad {
  /// Differences between the save's origin and the game, shown as warnings.
  pub(crate) differences: Vec<SaveDifference>,
  /// Parts the tolerant read skipped, defaulted or dropped, then those dropped as the game's definitions no longer take
  /// them.
  pub(crate) notes: Vec<String>,
  /// Proof of the loaded state by its digest.
  pub(crate) proof: GameSaveProof,
}

impl GameSaveLoad {
  /// Loads the save of `header` and decompressed `body` into `state`, whose session has `context`.
  ///
  /// The save is read, proven, then reconciled with this game's definitions, and only then replaces the state. A
  /// provable save must match its recorded digest; for any other the digest only sets the proof.
  ///
  /// # Errors
  ///
  /// Returns an error, with the state unchanged, when the body does not read, a provable save has another digest, the
  /// save is of another level, or the physics world refuses a saved actor.
  pub(crate) fn apply(
    state: &mut GameState,
    header: &SaveHeader,
    body: &[u8],
    context: &GameSaveContext,
  ) -> XrfResult<Self> {
    let current: SaveOrigin = context.create_origin(SaveLevel {
      name: state.level.name.clone(),
      identity: state.level.identity,
    });
    let differences: Vec<SaveDifference> = header.origin.compare(&current);
    let is_provable: bool = header.origin.is_provable_by(&current);
    let (mut saved, read): (GameSaved, Vec<StateReadNote>) = state.read_saved(body)?;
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

    let changes: StateKeyChanges = SaveOrigin::list_changes(&differences);
    let dropped: Vec<String> = saved.reconcile(&state.static_data, &changes);
    let reconciled: GameStateDigest = GameStateDigest::of_saved(header.moment.tick, &saved);

    state.load_saved(saved)?;

    // Putting the save in place changes nothing more of it, or the game played on is not the one saved.
    let loaded: GameStateDigest = GameStateDigest::of(header.moment.tick, state);

    if loaded != reconciled {
      log::error!(
        "The load put in place a state digesting {loaded} where the save came to {reconciled}: the load changed a part \
         it read"
      );
      proof = GameSaveProof::Parted;
    }

    Ok(Self {
      differences,
      notes: read.iter().map(ToString::to_string).chain(dropped).collect(),
      proof,
    })
  }
}
