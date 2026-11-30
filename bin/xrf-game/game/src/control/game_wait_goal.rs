use std::sync::Arc;

use xrf_game_loop::{GameLoop, LoopFrame};
use xrf_game_mcp::GameWaitUntil;
use xrf_logging::LogWatch;

use crate::control::game_control_read::GameControlRead;
use crate::control::game_wait_log::GameWaitLog;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;

/// What a wait the control endpoint took waits for, made absolute as it was taken: a tick the loop's latest frame
/// reaches, the game time it reaches in milliseconds since the game began, or a record the watch armed then meets.
#[derive(Debug)]
pub(crate) enum GameWaitGoal {
  /// The tick the loop's latest frame reaches.
  Tick(u64),
  /// The game time the latest frame reaches, in milliseconds since the game began.
  Elapsed(u64),
  /// A record the watch meets.
  Log(LogWatch),
}

impl GameWaitGoal {
  /// The goal `until` asks for, taken now: ticks and game seconds counted from `game_loop`'s latest frame, a log text
  /// watched on `log` from now; or why it cannot be waited for: a tick or time goal while no loop runs yet. Its
  /// bounds were checked as the request was taken (`GameRequestKind::check`).
  pub(crate) fn of(
    until: GameWaitUntil,
    game_loop: Option<&GameLoop<GameState>>,
    log: &GameWaitLog,
  ) -> Result<Self, String> {
    // A tick or time goal needs the loop; its latest frame, none before the first, is where a relative one counts from.
    let latest = || -> Result<Option<Arc<LoopFrame<GameFrame>>>, String> {
      Ok(game_loop.ok_or(GameControlRead::OPENING)?.get_feed().get_latest())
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

  /// Whether `frame`, the loop's latest, meets the goal; a log goal is never met by a frame.
  pub(crate) fn is_reached(&self, frame: &LoopFrame<GameFrame>) -> bool {
    match self {
      Self::Tick(tick) => frame.tick >= *tick,
      Self::Elapsed(elapsed) => frame.state.elapsed >= *elapsed,
      Self::Log(_) => false,
    }
  }

  /// The goal as a failure names what was short of it: `tick 4210`, `game time 3600.0 s`, or the log's watch.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Tick(tick) => format!("tick {tick}"),
      Self::Elapsed(elapsed) => format!("game time {:.1} s", *elapsed as f64 / 1000.0),
      Self::Log(_) => String::from("the log record"),
    }
  }
}
