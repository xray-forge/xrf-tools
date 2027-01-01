use std::sync::Arc;

use xrf_game_graph::WorldGraph;
use xrf_game_save::{SaveHeader, SaveOrigin};
use xrf_game_state::GamePauseReason;

use crate::flow::game_server::GameServer;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_work::GameLoadWork;
use crate::load::restore::game_restore::GameRestore;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_read::GameSaveRead;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;

impl<P: GameLoadParts> GameServer<P> {
  /// Loads the save `read` from the store. A game on the save's level, with its player's creature, takes it in place,
  /// also while the view of a save put in place before still shows; otherwise a new session opens from the save. The
  /// loop must have answered every save before it ([`Self::is_restoring`]).
  ///
  /// The reply is sent once the save is in place or opening, or at once for a save that cannot open over the game
  /// played, which then plays on.
  pub(crate) fn load_read(&mut self, read: GameSaveRead) {
    if let Some(refusal) = self.find_refusal(&read.read.file.header) {
      let _ = read.reply.send(Err(refusal));

      return;
    }

    let Some(simulation) = self.find_restorable(&read.read.file.header) else {
      self.open_saved(read);

      return;
    };
    let name: String = read.name.clone();

    drop(simulation.get_loop().pause(GamePauseReason::LOAD));

    let restore: GameRestore = GameRestore::start(simulation, read);

    // A restored save reports no stages.
    self.begin_load(
      GameLoadWork::Restore(restore),
      name,
      Arc::new(GameLoadProgress::new(&[])),
    );
  }

  /// Returns whether the loop has yet to answer a save it restores.
  pub(super) fn is_restoring(&self) -> bool {
    self
      .load
      .as_ref()
      .is_some_and(|load| matches!(load.work, Some(GameLoadWork::Restore(_))))
  }

  /// Returns the reason that a save of `header` does not open over the running game: it replays a recording, or its
  /// world lacks the save's level. Returns `None` for one that may open, and with no game running.
  fn find_refusal(&self, header: &SaveHeader) -> Option<String> {
    if self.is_replaying() {
      return Some(String::from("a replay loads saves only where its recording did"));
    }

    let level: &str = &header.origin.level.name;
    let graph: &WorldGraph = self.simulation.as_ref()?.get_levels().get_graph();

    graph
      .get_levels()
      .iter()
      .all(|known| known.name != level)
      .then(|| format!("it was made on the level '{level}', which the world does not have"))
  }

  /// Returns the running game if a save of `header` can be restored into it: opened and in no level change, on the same
  /// level, and played as the same creature, whose settings the game read as it opened.
  fn find_restorable(&self, header: &SaveHeader) -> Option<&GameSimulation> {
    let origin: &SaveOrigin = &header.origin;

    self.simulation.as_ref().filter(|simulation| {
      self.load.as_ref().is_none_or(|load| load.kind == GameLoadKind::Restore)
        && simulation.get_save_context().get_actor() == header.player.entity
        && simulation.get_level() == origin.level.name
    })
  }

  /// Stops any game, then opens the save `read` as a new session. Replies `Opening` at once; a later
  /// failure is logged.
  fn open_saved(&mut self, read: GameSaveRead) {
    let GameSaveRead {
      name,
      read,
      reply,
      loading,
    } = read;
    let opening: GameLoadOutcome = GameLoadOutcome::Opening {
      name: name.clone(),
      backup_reason: read.backup_reason.clone(),
    };

    let request: GameLoadRequest = self.create_request(GameLoadSource::Saved {
      name,
      read: Arc::new(read),
    });

    self.begin_opening(request, false);
    drop(loading);

    let _ = reply.send(Ok(opening));
  }
}
