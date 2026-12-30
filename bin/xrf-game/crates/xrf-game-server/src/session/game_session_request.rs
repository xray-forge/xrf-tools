use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_movement::MovementMode;
use xrf_game_objects::EntityName;
use xrf_game_save::{SaveHeader, SaveRead};
use xrf_game_state::{GameDefinitions, GameRules, NewGame};

use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;

/// Session to open on a mounted tree: a load's request with everything about its game settled.
#[derive(Clone, Debug)]
pub(crate) struct GameSessionRequest {
  /// New game the session starts as. For a save it has the save's seed and actor, and the save's body then sets
  /// everything else.
  pub(crate) game: NewGame,
  /// Save the session opens from; `None` for a new game.
  pub(crate) saved: Option<Arc<SaveRead>>,
  /// Level the session opens on: that of the save it opens from. Without one, the level the player is placed on.
  pub(crate) level: Option<String>,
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
  /// Returns an invalid error for a new game, a difficulty or a preset that no definition declares.
  pub(crate) fn resolve(request: &GameLoadRequest, definitions: &GameDefinitions) -> XrfResult<Self> {
    let (game, level, saved): (NewGame, Option<String>, Option<Arc<SaveRead>>) = match &request.game {
      GameLoadSource::New(options) => (definitions.resolve_new_game(options.clone())?, None, None),
      GameLoadSource::Recorded { game, level } => (game.clone(), level.clone(), None),
      GameLoadSource::Saved { name: _, read } => {
        let header: &SaveHeader = &read.file.header;

        (
          Self::create_saved_start(header),
          Some(header.origin.level.name.clone()),
          Some(Arc::clone(read)),
        )
      }
    };

    Ok(Self {
      game,
      saved,
      level,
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
      seed: header.seed,
      rules: GameRules::default(),
      actor: (!actor.is_empty()).then(|| EntityName::new(actor)),
      loadout: None,
      facts: Default::default(),
    }
  }
}
