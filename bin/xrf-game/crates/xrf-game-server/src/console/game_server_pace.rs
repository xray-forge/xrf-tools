use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopPace, LoopPaceTaken, LoopStepTaken};
use xrf_game_state::{GamePauseReason, GameState};

/// Running loop lent to the pace commands: the developer pause, the menu's hold and steps. They change no state, so
/// they are never recorded and work during replays. Each answers once the loop takes it.
pub struct GameServerPace<'a> {
  /// Running game loop.
  pub(crate) game_loop: &'a GameLoop<GameState>,
}

impl GameServerPace<'_> {
  /// Maximum ticks per step: one game hour at 100 ticks per second.
  pub(crate) const MOST_TICKS: u64 = 360_000;

  /// Note added to commands sent while paused.
  pub(crate) const TAKEN_LATER: &'static str = "Taken once the game steps again";

  /// Runs `pause [on|off]`: `switch` holds or releases the developer pause, and `None` toggles it. A running step ends
  /// in every case.
  pub(crate) fn pause(&self, switch: Option<bool>) -> ConsoleReply {
    let is_held: bool = match switch {
      Some(is_held) => is_held,
      None => !self
        .game_loop
        .get_snapshots()
        .get_pace()
        .is_still_by(GamePauseReason::DEVELOPER),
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

  /// Runs `menu [on|off]`: `switch` opens the menu, which holds the game under its own reason, or closes it, and `None`
  /// toggles it. The developer pause is unchanged.
  pub fn menu(&self, switch: Option<bool>) -> ConsoleReply {
    let is_open: bool = match switch {
      Some(is_open) => is_open,
      // The menu counts as open while its hold stands, even during a step.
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

  /// Puts the line `done` before the pace `answer`, as `Menu open`, then `Paused at tick 4210`.
  fn describe_menu(done: &str, answer: ConsoleAnswer) -> ConsoleAnswer {
    let mut answer: ConsoleAnswer = answer;

    answer.lines.insert(0, String::from(done));

    answer
  }

  /// Runs `step [ticks]`: runs `ticks` ticks at the normal rate, then pauses. The command's declaration limits them to
  /// 1 to [`Self::MOST_TICKS`].
  pub(crate) fn step(&self, ticks: u64) -> ConsoleReply {
    ConsoleReply::later(
      self.game_loop.step(GamePauseReason::DEVELOPER, ticks),
      Self::describe_step,
    )
  }

  /// Describes a taken pause and the step it stopped, as `Step to tick 4210 stopped: paused at tick 4105`.
  fn describe_paused(taken: LoopPaceTaken) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![match (taken.pace, taken.ended_step) {
      (LoopPace::Paused { tick, .. }, Some(until)) => format!("Step to tick {until} stopped: paused at tick {tick}"),
      (LoopPace::Paused { tick, .. }, None) => format!("Paused at tick {tick}"),
      (LoopPace::Stepping { until, .. }, _) => format!("Steps on to tick {until}, paused there"),
      (LoopPace::Running, _) => String::from("Running: the pause was not taken"),
    }])
  }

  /// Describes a taken resume: running, or the reasons that still hold the game, and the step it ended, as
  /// `Step to tick 4210 ended: running`.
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

  /// Describes a taken step: its ticks, the tick it runs from and the one it pauses at.
  fn describe_step(taken: LoopStepTaken) -> ConsoleAnswer {
    let LoopStepTaken { from, until } = taken;
    let ticks: u64 = until - from;

    ConsoleAnswer::succeed(vec![format!(
      "Steps {ticks} {} from tick {from}, pausing at {until}",
      if ticks == 1 { "tick" } else { "ticks" }
    )])
  }
}
