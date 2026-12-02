use std::sync::Arc;

use xrf_game_loop::{GameLoop, LoopFrame};
use xrf_game_mcp::GameWaitUntil;
use xrf_logging::LogWatch;

use crate::control::game_control_read::GameControlRead;
use crate::control::game_wait_log::GameWaitLog;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;

/// Wait goal made absolute when taken: a tick, game time in milliseconds since start, or a log watch armed then.
#[derive(Debug)]
pub(crate) enum GameWaitGoal {
  /// Tick the latest frame reaches.
  Tick(u64),
  /// Game time in milliseconds since start the latest frame reaches.
  Elapsed(u64),
  /// Log watch.
  Log(LogWatch),
}

impl GameWaitGoal {
  /// Creates the goal for `until`: ticks and seconds counted from `game_loop`'s latest frame, log text watched on `log`
  /// from now. Fails for tick or time goals with no loop; bounds were checked by `GameRequestKind::check`.
  pub(crate) fn of(
    until: GameWaitUntil,
    game_loop: Option<&GameLoop<GameState>>,
    log: &GameWaitLog,
  ) -> Result<Self, String> {
    // A tick or time goal needs the loop; its latest frame, none before the first, is where a relative one counts from.
    let latest = || -> Result<Option<Arc<LoopFrame<GameFrame>>>, String> {
      Ok(game_loop.ok_or(GameControlRead::OPENING)?.get_snapshots().get_latest())
    };

    match until {
      GameWaitUntil::Log { text } => Ok(Self::Log(log.arm(&text))),
      GameWaitUntil::Tick { tick } => latest().map(|_| Self::Tick(tick)),
      GameWaitUntil::Ticks { ticks } => {
        latest().map(|frame| Self::Tick(frame.map_or(0, |frame| frame.tick).saturating_add(ticks)))
      }
      // A span checked finite and not below zero; the cast saturates past what a count of milliseconds holds.
      GameWaitUntil::GameSeconds { seconds } => latest().map(|frame| {
        Self::Elapsed(
          frame
            .map_or(0, |frame| frame.state.elapsed)
            .saturating_add((seconds * 1000.0).round() as u64),
        )
      }),
    }
  }

  /// Returns whether the latest `frame` meets the goal; never for log goals.
  pub(crate) fn is_reached(&self, frame: &LoopFrame<GameFrame>) -> bool {
    match self {
      Self::Tick(tick) => frame.tick >= *tick,
      Self::Elapsed(elapsed) => frame.state.elapsed >= *elapsed,
      Self::Log(_) => false,
    }
  }

  /// Describes the goal for failures: `tick 4210`, `game time 3600.0 s`, or the log watch.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Tick(tick) => format!("tick {tick}"),
      Self::Elapsed(elapsed) => format!("game time {:.1} s", *elapsed as f64 / 1000.0),
      Self::Log(_) => String::from("the log record"),
    }
  }
}
