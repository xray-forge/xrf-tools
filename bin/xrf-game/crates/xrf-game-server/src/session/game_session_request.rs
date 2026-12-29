use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_movement::MovementMode;
use xrf_game_objects::EntityName;
use xrf_game_save::{SaveHeader, SaveRead};
use xrf_game_state::{GameRules, NewGame, NewGameDefinitions};

use crate::host::game_file_system::GameFileSystem;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;

/// Session to open on a mounted tree: a load's request with everything about its game settled.
#[derive(Clone, Debug)]
pub(crate) struct GameSessionRequest {
  /// New game the session starts as. For a save it has the save's spawn, seed and actor, and the save's body then sets
  /// everything else.
  pub(crate) game: NewGame,
  /// Save the session opens from; `None` for a new game.
  pub(crate) saved: Option<Arc<SaveRead>>,
  pub(crate) mode: MovementMode,
  /// Recording to write or replay; `None` for an unrecorded session.
  pub(crate) recording: Option<GameRecordingRequest>,
  /// Whether the loop starts under the developer pause.
  pub(crate) is_paused: bool,
}

impl GameSessionRequest {
  /// Settles `request`, with what its new game leaves out as the tree's `definitions` have it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a new game that no definition declares, or one without a valid spawn name.
  pub(crate) fn resolve(request: &GameLoadRequest, definitions: &NewGameDefinitions) -> XrfResult<Self> {
    let (game, saved): (NewGame, Option<Arc<SaveRead>>) = match &request.game {
      GameLoadSource::New(options) => (definitions.resolve(options.clone())?, None),
      GameLoadSource::Recorded(game) => (game.clone(), None),
      GameLoadSource::Saved { name: _, read } => (Self::create_saved_start(&read.file.header), Some(Arc::clone(read))),
    };

    if let Some(reason) = GameFileSystem::check_spawn_name(&game.spawn) {
      return Err(XrfError::invalid(reason));
    }

    Ok(Self {
      game,
      saved,
      mode: request.mode,
      recording: request.recording.clone(),
      is_paused: request.is_paused,
    })
  }

  /// Returns the seed that picks the loading picture: the new game's, or 0 for a save.
  pub(crate) fn get_picture_seed(&self) -> u64 {
    if self.saved.is_some() { 0 } else { self.game.seed }
  }

  /// Creates the new game that a save of `header` opens over.
  fn create_saved_start(header: &SaveHeader) -> NewGame {
    let actor: &str = &header.player.entity;

    NewGame {
      spawn: header.origin.spawn.clone(),
      seed: header.seed,
      rules: GameRules::default(),
      actor: (!actor.is_empty()).then(|| EntityName::new(actor)),
      loadout: None,
      facts: Default::default(),
    }
  }
}
