use xrf_game_console::{ConsoleAnswer, ConsolePending, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopPace, LoopPaceTaken, LoopStepTaken};

use crate::console::game_console_switch::GameConsoleSwitch;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_state::GameState;

/// The running game's loop as the pace commands are lent it for a line: the developer's hold put on or let go, and
/// steps under it. Neither moves the state, so neither is recorded, and both work during a replay. Each answers once
/// the loop took it, its pace published before.
pub(crate) struct GameConsolePace<'a> {
  /// The running game's loop, which takes the hold and the steps.
  pub game_loop: &'a GameLoop<GameState>,
}

impl GameConsolePace<'_> {
  /// The most ticks one step runs: an hour of the game at 100 ticks a second; a longer one is the game left running.
  pub(crate) const MOST_TICKS: u64 = 360_000;

  /// What a command sent while the game stands still adds to its answer: it waits for the tick that takes it.
  pub(crate) const TAKEN_LATER: &'static str = "Taken once the game steps again";

  /// `pause [on|off]`: holds the game for the developer where it stands, lets that hold go, or switches it with no
  /// argument: a game the developer holds still runs again, one running or stepping is held. A step running ends with
  /// either, held where it stands or running on.
  pub(crate) fn pause(&self, argument: Option<&str>) -> ConsoleReply {
    let is_held: bool = match GameConsoleSwitch::read(argument.unwrap_or_default()) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => !self
        .game_loop
        .get_feed()
        .get_pace()
        .is_still_by(GamePauseReason::DEVELOPER),
      Err(refusal) => return ConsoleReply::Now(refusal),
    };

    if is_held {
      ConsoleReply::Later(ConsolePending::new(
        self.game_loop.pause(GamePauseReason::DEVELOPER),
        Self::describe_paused,
      ))
    } else {
      ConsoleReply::Later(ConsolePending::new(
        self.game_loop.resume(GamePauseReason::DEVELOPER),
        Self::describe_resumed,
      ))
    }
  }

  /// `step [ticks]`: runs the game `ticks` ticks, one with none, at its rate, then holds it for the developer, paused
  /// or running before; refused for a count that is no whole number from 1 to [`Self::MOST_TICKS`].
  pub(crate) fn step(&self, argument: Option<&str>) -> ConsoleReply {
    let text: &str = argument.unwrap_or_default().trim();
    let ticks: Option<u64> = if text.is_empty() {
      Some(1)
    } else {
      text.parse::<u64>().ok()
    };
    let Some(ticks) = ticks.filter(|ticks| (1..=Self::MOST_TICKS).contains(ticks)) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{text}' is no count of ticks: give a whole number from 1 to {}",
        Self::MOST_TICKS
      )));
    };

    ConsoleReply::Later(ConsolePending::new(
      self.game_loop.step(GamePauseReason::DEVELOPER, ticks),
      Self::describe_step,
    ))
  }

  /// What a pause answers once taken: where the game stands still, after the step it stopped where one ran, as
  /// `Step to tick 4210 stopped: paused at tick 4105`.
  fn describe_paused(taken: LoopPaceTaken) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![match (taken.pace, taken.ended_step) {
      (LoopPace::Paused { tick, .. }, Some(until)) => format!("Step to tick {until} stopped: paused at tick {tick}"),
      (LoopPace::Paused { tick, .. }, None) => format!("Paused at tick {tick}"),
      (LoopPace::Stepping { until, .. }, _) => format!("Steps on to tick {until}, paused there"),
      (LoopPace::Running, _) => String::from("Running: the pause was not taken"),
    }])
  }

  /// What letting the developer's hold go answers once taken: running, or who still holds the game, after the step it
  /// ended where one ran, as `Step to tick 4210 ended: running`.
  fn describe_resumed(taken: LoopPaceTaken) -> ConsoleAnswer {
    let LoopPaceTaken { pace, ended_step } = taken;
    let names: Vec<&str> = pace.get_holds().iter().map(|reason| reason.get_name()).collect();
    let names: String = names.join(", ");

    ConsoleAnswer::succeed(vec![match (pace.is_running(), ended_step) {
      (true, None) => String::from("Running"),
      (false, None) => format!("Still paused by: {names}"),
      (true, Some(until)) => format!("Step to tick {until} ended: running"),
      (false, Some(until)) => format!("Step to tick {until} ended: still paused by {names}"),
    }])
  }

  /// What a step answers once taken: how far it runs and where it pauses.
  fn describe_step(taken: LoopStepTaken) -> ConsoleAnswer {
    let LoopStepTaken { from, until } = taken;
    let ticks: u64 = until - from;

    ConsoleAnswer::succeed(vec![format!(
      "Steps {ticks} {} from tick {from}, pausing at {until}",
      if ticks == 1 { "tick" } else { "ticks" }
    )])
  }
}
