use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::StateReadNote;
use xrf_game_save::{SaveDifference, SaveHeader, SaveLevel, SaveOrigin};
use xrf_game_state::{GameSaved, GameState, GameStateDigest};

use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_proof::GameSaveProof;

/// Result of loading a save into the game's state.
#[derive(Debug)]
pub(crate) struct GameSaveLoad {
  /// Differences between the save's origin and the game, shown as warnings.
  pub(crate) differences: Vec<SaveDifference>,
  /// Parts the tolerant read skipped, defaulted or dropped.
  pub(crate) notes: Vec<StateReadNote>,
  /// Proof of the loaded state by its digest.
  pub(crate) proof: GameSaveProof,
}

impl GameSaveLoad {
  /// Loads the save of `header` and decompressed `body` into `state`, whose session has `context`.
  ///
  /// The state is replaced only after the body reads and, for a provable save, matches its recorded digest. For any
  /// other save the digest only sets the proof. The loaded state is digested again, and a mismatch sets the proof to
  /// `Parted`.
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
    let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(body)?;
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

    // The loaded state must have the digest of the state read; a load that changes a saved part proves nothing about
    // the game played on.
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
