use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopPace, LoopPaceTaken, LoopStepTaken};

use crate::console::game_console_switch::GameConsoleSwitch;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_state::GameState;

/// Loop lent to pace commands: the developer pause, the menu's hold and steps. None changes state, so none is recorded
/// and all work during replays; each answers once the loop takes it.
pub(crate) struct GameConsolePace<'a> {
  /// Running game loop.
  pub game_loop: &'a GameLoop<GameState>,
}

impl GameConsolePace<'_> {
  /// Maximum ticks per step: one game hour at 100 ticks per second.
  pub(crate) const MOST_TICKS: u64 = 360_000;

  /// Note added to commands sent while paused.
  pub(crate) const TAKEN_LATER: &'static str = "Taken once the game steps again";

  /// Runs `pause [on|off]`: holds, releases or switches the developer pause. A running step ends either way.
  pub(crate) fn pause(&self, argument: Option<&str>) -> ConsoleReply {
    let is_held: bool = match GameConsoleSwitch::read(argument.unwrap_or_default()) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => !self
        .game_loop
        .get_snapshots()
        .get_pace()
        .is_still_by(GamePauseReason::DEVELOPER),
      Err(refusal) => return ConsoleReply::Now(refusal),
    };

    if is_held {
      ConsoleReply::later(self.game_loop.pause(GamePauseReason::DEVELOPER), Self::describe_paused)
    } else {
      ConsoleReply::later(
        self.game_loop.resume(GamePauseReason::DEVELOPER),
        Self::describe_resumed,
      )
    }
  }

  /// Runs `menu [on|off]` over a game played: opens the menu (`On`), holding the game under its own reason, closes it
  /// (`Off`), releasing only that, or switches (`None`). The developer pause is left as it stands either way.
  pub(crate) fn menu(&self, switch: Option<GameConsoleSwitch>) -> ConsoleReply {
    let is_open: bool = match switch {
      Some(switch) => switch.is_on(),
      // Open while its hold stands, a step run under it included.
      None => !self
        .game_loop
        .get_snapshots()
        .get_pace()
        .is_held_by(GamePauseReason::MENU),
    };

    if is_open {
      ConsoleReply::later(self.game_loop.pause(GamePauseReason::MENU), |taken: LoopPaceTaken| {
        Self::describe_menu("Menu open", Self::describe_paused(taken))
      })
    } else {
      ConsoleReply::later(self.game_loop.resume(GamePauseReason::MENU), |taken: LoopPaceTaken| {
        Self::describe_menu("Menu closed", Self::describe_resumed(taken))
      })
    }
  }

  /// Leads the pace `answer` with what the menu did, as `Menu open`, then `Paused at tick 4210`.
  fn describe_menu(done: &str, answer: ConsoleAnswer) -> ConsoleAnswer {
    let ConsoleAnswer { mut lines, is_failed } = answer;

    lines.insert(0, String::from(done));

    ConsoleAnswer { lines, is_failed }
  }

  /// Runs `step [ticks]`: runs `ticks` ticks (1 by default) at the normal rate, then pauses. Refuses counts outside 1
  /// to [`Self::MOST_TICKS`].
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

    ConsoleReply::later(
      self.game_loop.step(GamePauseReason::DEVELOPER, ticks),
      Self::describe_step,
    )
  }

  /// Describes a taken pause, including a stopped step, as `Step to tick 4210 stopped: paused at tick 4105`.
  fn describe_paused(taken: LoopPaceTaken) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![match (taken.pace, taken.ended_step) {
      (LoopPace::Paused { tick, .. }, Some(until)) => format!("Step to tick {until} stopped: paused at tick {tick}"),
      (LoopPace::Paused { tick, .. }, None) => format!("Paused at tick {tick}"),
      (LoopPace::Stepping { until, .. }, _) => format!("Steps on to tick {until}, paused there"),
      (LoopPace::Running, _) => String::from("Running: the pause was not taken"),
    }])
  }

  /// Describes a taken resume: running, or who still holds the game, including an ended step, as `Step to tick 4210
  /// ended: running`.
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

  /// Describes a taken step: its end tick and where it pauses.
  fn describe_step(taken: LoopStepTaken) -> ConsoleAnswer {
    let LoopStepTaken { from, until } = taken;
    let ticks: u64 = until - from;

    ConsoleAnswer::succeed(vec![format!(
      "Steps {ticks} {} from tick {from}, pausing at {until}",
      if ticks == 1 { "tick" } else { "ticks" }
    )])
  }
}
