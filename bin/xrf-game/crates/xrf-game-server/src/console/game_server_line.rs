use std::fmt::Display;
use std::sync::mpsc::Receiver;

use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleReply, ConsoleValue, ConsoleVariable, Pending};
use xrf_game_loop::{GameLoop, LoopAnswer, LoopError, LoopOutcome};
use xrf_game_state::{GameCommand, GameError, GameState};
use xrf_logging::LogLevels;

use crate::console::commands::play::game_travel_command::GameTravelCommand;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_game::GameServerGame;
use crate::console::game_server_pace::GameServerPace;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_read::GameRead;
use crate::save::game_save_frame::GameSaveFrame;
use crate::save::game_server_saves::GameServerSaves;

/// State one line of the server's commands runs against: the running game's loop and A-Life history, absent while no
/// game runs, the run's saves with the frame a save takes as its thumbnail, the run's level, what play tells of the
/// game (whether it is played, its game graph's levels), the process logger's levels and the effects lines ask of play.
/// It holds no variables: those are presentation's settings.
pub struct GameServerLine<'a> {
  /// The running game's simulation; `None` while no game runs.
  pub game: Option<GameServerGame<'a>>,
  /// The run's saves, which the save commands list, read and delete; `None` for a run that keeps none.
  pub saves: Option<&'a GameServerSaves>,
  /// The frame a save the line writes takes as its thumbnail, from a run that shows the game; `None` without a view.
  pub frame: Option<GameSaveFrame>,
  /// Whether the run is a development one, in the menu as in a game: development commands run only then.
  pub is_development: bool,
  /// Whether a game is played: open, with no load's view over it.
  pub is_played: bool,
  /// Whether a load runs, over a game played on as a seamless level change included: no level change begins under it.
  pub is_loading: bool,
  /// Game graph level names of the game running, in graph order; empty with none.
  pub levels: Vec<String>,
  /// The process logger's levels, which `log level` shows and sets.
  pub log_levels: &'a LogLevels,
  /// Effects lines ask of play, applied once the line ran, in order.
  pub effects: &'a mut Vec<GameServerEffect>,
}

impl GameServerLine<'_> {
  /// Answer to game reads while no game runs, also shown by panels for such controls.
  pub const NO_GAME: &'static str = "No game runs: wait for the one opening, or start one with 'start <spawn>'";

  /// Answer to a command acting for the player, its owner unnamed, while no game runs to have one.
  pub(crate) const NO_PLAYER: &'static str = "No game runs, so there is no player to act for";

  /// Why the save commands refuse in a run that keeps no saves.
  pub const NO_SAVES: &'static str = "this run keeps no saves";

  /// Asks the running game `read`, answered once the loop reads it between ticks and wakes the main thread; at once
  /// when no game runs.
  pub fn ask<Q: GameRead>(&self, read: Q) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    ConsoleReply::Later(read.ask(game, Q::describe, ConsoleReply::LOST))
  }

  /// Sends `command` as [`Self::send_taken`] does, answering `done`.
  pub(crate) fn send(&mut self, command: GameCommand, done: &str) -> ConsoleReply {
    let done: String = String::from(done);

    self.send_taken(command, move |_| ConsoleAnswer::succeed(vec![done.clone()]))
  }

  /// Sends `command` to the loop, answering `taken` of the tick that took it or `Not taken: <why>` when the state
  /// refuses. Refused at once with no game or when the loop refuses (`GameLoop::send`: replay or stopped). While paused
  /// it answers `taken` of no tick at once, its lines closed by a note as the next step takes the command, which is
  /// then followed for its runner to tell a refusal ([`GameServerEffect::Follow`]).
  pub fn send_taken(
    &mut self,
    command: GameCommand,
    taken: impl Fn(Option<u64>) -> ConsoleAnswer + 'static,
  ) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    let is_paused: bool = game.get_snapshots().is_paused();
    let answer: Receiver<LoopAnswer<GameError>> = match game.send_answered(command) {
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
      move |answer: LoopAnswer<GameError>| match answer.outcome {
        LoopOutcome::Taken => taken(Some(answer.tick)),
        LoopOutcome::Refused(refusal) => ConsoleAnswer::fail(Self::describe_not_taken(refusal)),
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

  /// Describes a command refusal.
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

  /// Runs `act` on the A-Life history, or answers that no game runs.
  pub(crate) fn with_alife_history(&self, act: impl FnOnce(&GameAlifeHistory) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game {
      Some(game) => act(game.alife_history),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Returns the player's raw id as the latest frame names it; `None` with no game or before its first frame.
  pub(crate) fn find_player(&self) -> Option<u64> {
    self
      .get_loop()?
      .get_snapshots()
      .get_latest()
      .map(|frame| frame.state.player.get_raw())
  }

  /// Returns the running game's loop, `None` while no game runs.
  pub fn get_loop(&self) -> Option<&GameLoop<GameState>> {
    self.game.map(|game| game.game_loop)
  }
}

impl ConsoleContext for GameServerLine<'_> {
  /// Answers the run's level, as its command line resolved it.
  fn is_development(&self) -> bool {
    self.is_development
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    Vec::new()
  }

  fn set_variable(&mut self, name: &str, _: &str) -> ConsoleAnswer {
    ConsoleAnswer::fail(format!("No variable is named '{name}'"))
  }

  /// Lists the game graph's levels while a game runs; the tree's spawns are listed nowhere yet, so a spawn's word is
  /// play's to check.
  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    match list {
      GameTravelCommand::LEVELS => {
        (!self.levels.is_empty()).then(|| self.levels.iter().map(|level| ConsoleValue::new(level, "")).collect())
      }
      _ => None,
    }
  }
}
