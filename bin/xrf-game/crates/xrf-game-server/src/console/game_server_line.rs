use std::fmt::Display;
use std::sync::mpsc::Receiver;

use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleReply, ConsoleValue, ConsoleVariable, Pending};
use xrf_game_loop::{GameLoop, LoopAnswer, LoopError, LoopPace, LoopReply};
use xrf_game_state::{GameCommand, GameCommandKind, GameCommandSource, GameError, GamePauseReason, GameState};
use xrf_logging::LogLevels;

use crate::console::commands::play::game_travel_command::GameTravelCommand;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_game::GameServerGame;
use crate::console::game_server_pace::GameServerPace;
use crate::read::events::game_event_histories::GameEventHistories;
use crate::read::game_read::GameRead;
use crate::save::game_save_frame::GameSaveFrame;
use crate::save::game_server_saves::GameServerSaves;

/// State one line of the server's commands runs against. It holds no variables: those are presentation's settings.
pub struct GameServerLine<'a> {
  /// Sender of the line's commands.
  pub source: GameCommandSource,
  /// Running game; `None` while no game runs.
  pub game: Option<GameServerGame<'a>>,
  /// Saves of the run; `None` for a run that keeps none.
  pub saves: Option<&'a GameServerSaves>,
  /// Frame a save takes as its thumbnail; `None` for a run without a view.
  pub frame: Option<GameSaveFrame>,
  /// Whether the run is a development one, which development commands require.
  pub is_development: bool,
  /// Whether a game is open with no load's view over it.
  pub is_played: bool,
  /// Whether a load runs, a seamless level change included. No level change begins during one.
  pub is_loading: bool,
  /// Level names of the running game's graph, in graph order; empty while no game runs.
  pub levels: Vec<String>,
  /// Levels of the process logger, which `log level` shows and sets.
  pub log_levels: &'a LogLevels,
  /// Effects the line requests, applied in order after it returns.
  pub effects: &'a mut Vec<GameServerEffect>,
}

impl GameServerLine<'_> {
  /// Answer to game reads while no game runs, also shown by panels.
  pub const NO_GAME: &'static str = "No game runs: wait for the one opening, or start one with 'start'";

  /// Answer to a command for the player while no game runs.
  pub(crate) const NO_PLAYER: &'static str = "No game runs, so there is no player to act for";

  /// Reason the save commands refuse in a run that keeps no saves.
  pub const NO_SAVES: &'static str = "this run keeps no saves";

  /// Requests `read` from the running game, and answers once the loop reads it between ticks. Fails at once when no
  /// game runs.
  pub fn ask<Q: GameRead>(&self, read: Q) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    ConsoleReply::Later(read.ask(game, Q::describe, ConsoleReply::LOST))
  }

  /// Sends `command` as [`Self::send_taken`] does, and answers `done`.
  pub(crate) fn send(&mut self, command: GameCommandKind, done: &str) -> ConsoleReply {
    let done: String = String::from(done);

    self.send_taken(command, move |_| ConsoleAnswer::succeed(vec![done.clone()]))
  }

  /// Sends `command` to the loop as the line's source. Answers `taken` with the tick that took it, or
  /// `Not taken: <reason>` when the state refuses it or a save is loaded first. Fails at once with no game, during a
  /// replay, or after the loop stopped.
  ///
  /// While the game is paused, answers `taken` with no tick at once and adds a note that the next step takes the
  /// command. A [`GameServerEffect::Follow`] then reports a later refusal.
  pub fn send_taken(
    &mut self,
    command: GameCommandKind,
    taken: impl Fn(Option<u64>) -> ConsoleAnswer + 'static,
  ) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    let pace: LoopPace = game.get_snapshots().get_pace();
    // The hold of a load that ended is let go of already, even where the loop has not told so yet.
    let is_paused: bool = pace.is_paused() && (self.is_loading || GamePauseReason::is_held_by_request(&pace));
    let answer: Receiver<LoopReply<GameError>> = match game.send_answered(GameCommand {
      source: self.source,
      kind: command,
    }) {
      Ok(answer) => answer,
      Err(refusal) => return ConsoleReply::Now(ConsoleAnswer::fail(Self::describe_not_taken(refusal))),
    };
    // No tick comes while paused, so the line is answered as sent.
    let sent: Option<ConsoleAnswer> = is_paused.then(|| {
      let mut sent: ConsoleAnswer = taken(None);

      sent.lines.push(String::from(GameServerPace::TAKEN_LATER));

      sent
    });
    let outcome: Pending<ConsoleAnswer> = Pending::new(
      answer,
      move |reply: LoopReply<GameError>| match reply {
        Ok(LoopAnswer { tick, outcome: Ok(()) }) => taken(Some(tick)),
        Ok(LoopAnswer {
          outcome: Err(refusal), ..
        }) => ConsoleAnswer::fail(Self::describe_not_taken(refusal)),
        Err(refusal) => ConsoleAnswer::fail(Self::describe_not_taken(refusal)),
      },
      // The loop stopped before the tick that would have taken it.
      Self::describe_not_taken(LoopError::Stopped),
    );

    match sent {
      Some(sent) => {
        self.effects.push(GameServerEffect::Follow { outcome });

        ConsoleReply::Now(sent)
      }
      None => ConsoleReply::Later(outcome),
    }
  }

  /// Describes a command's refusal.
  fn describe_not_taken(refusal: impl Display) -> String {
    format!("Not taken: {refusal}")
  }

  /// Runs `act` on the running game's pace, or answers that no game runs.
  pub fn with_pace(&self, act: impl FnOnce(&GameServerPace<'_>) -> ConsoleReply) -> ConsoleReply {
    match self.get_loop() {
      Some(game_loop) => act(&GameServerPace { game_loop }),
      None => ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME)),
    }
  }

  /// Runs `act` on the histories of the game's events, or answers that no game runs.
  pub(crate) fn with_histories(&self, act: impl FnOnce(&GameEventHistories) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game {
      Some(game) => act(game.histories),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Returns the player's raw id from the latest frame; `None` with no game or before its first frame.
  pub(crate) fn find_player(&self) -> Option<u64> {
    self
      .get_loop()?
      .get_snapshots()
      .get_latest()
      .map(|frame| frame.state.player.get_raw())
  }

  /// Returns the running game's loop; `None` while no game runs.
  pub fn get_loop(&self) -> Option<&GameLoop<GameState>> {
    self.game.map(|game| game.game_loop)
  }
}

impl ConsoleContext for GameServerLine<'_> {
  /// Returns whether the run is a development one.
  fn is_development(&self) -> bool {
    self.is_development
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    Vec::new()
  }

  fn set_variable(&mut self, name: &str, _: &str) -> ConsoleAnswer {
    ConsoleAnswer::fail(format!("No variable is named '{name}'"))
  }

  /// Lists the game graph's levels while a game runs.
  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    match list {
      GameTravelCommand::LEVELS => {
        (!self.levels.is_empty()).then(|| self.levels.iter().map(|level| ConsoleValue::new(level, "")).collect())
      }
      _ => None,
    }
  }
}
