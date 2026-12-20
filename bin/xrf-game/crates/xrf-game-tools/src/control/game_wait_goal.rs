use std::sync::Arc;

use xrf_game_loop::{GameLoop, LoopFrame};
use xrf_game_presentation::{GameLevelStreamingState, GameStreamedLevel};
use xrf_game_server::GameFlowStage;
use xrf_game_state::{GameFrame, GameState};
use xrf_game_wire::{GameWaitFlow, GameWaitUntil};
use xrf_logging::LogWatch;

use crate::control::game_wait_log::GameWaitLog;
use crate::control::read::game_read_line::GameReadLine;

/// Wait goal made absolute when taken: a tick, game time in milliseconds since start, a log watch armed then, or a flow
/// stage.
#[derive(Debug)]
pub(crate) enum GameWaitGoal {
  /// Tick the latest frame reaches.
  Tick(u64),
  /// Game time in milliseconds since start the latest frame reaches.
  Elapsed(u64),
  /// Log watch.
  Log(LogWatch),
  /// Flow stage the main thread reaches, with or without a game.
  Flow(GameFlowStage),
  /// Level the view holds, by name in any case, standing at `state` or past it.
  Level {
    name: String,
    state: GameLevelStreamingState,
  },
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
      Ok(game_loop.ok_or(GameReadLine::NO_LOOP)?.get_snapshots().get_latest())
    };

    match until {
      GameWaitUntil::Log { text } => Ok(Self::Log(log.arm(&text))),
      GameWaitUntil::Flow { flow } => Ok(Self::Flow(Self::read_flow(flow))),
      GameWaitUntil::LevelLoaded { level } => Ok(Self::Level {
        name: level,
        state: GameLevelStreamingState::Loaded,
      }),
      GameWaitUntil::LevelActive { level } => Ok(Self::Level {
        name: level,
        state: GameLevelStreamingState::Active,
      }),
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

  /// Returns the stage the wire's `flow` names, by the name the stage gives itself.
  pub(crate) fn read_flow(flow: GameWaitFlow) -> GameFlowStage {
    match flow {
      GameWaitFlow::Menu => GameFlowStage::Menu,
      GameWaitFlow::Loading => GameFlowStage::Loading,
      GameWaitFlow::Playing => GameFlowStage::Playing,
    }
  }

  /// Returns whether one of `levels` meets a level goal: named alike, in any case, at its state or past it.
  pub(crate) fn is_level_reached(name: &str, state: GameLevelStreamingState, levels: &[GameStreamedLevel]) -> bool {
    levels
      .iter()
      .any(|level| level.name.eq_ignore_ascii_case(name) && level.state >= state)
  }

  /// Returns whether the latest `frame` meets the goal; never for log, flow and level goals.
  pub(crate) fn is_reached(&self, frame: &LoopFrame<GameFrame>) -> bool {
    match self {
      Self::Tick(tick) => frame.tick >= *tick,
      Self::Elapsed(elapsed) => frame.state.elapsed >= *elapsed,
      Self::Log(_) | Self::Flow(_) | Self::Level { .. } => false,
    }
  }

  /// Describes the goal for failures: `tick 4210`, `game time 3600.0 s`, the log watch, `the flow playing`, or `the
  /// level jupiter loaded`.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Tick(tick) => format!("tick {tick}"),
      Self::Elapsed(elapsed) => format!("game time {:.1} s", *elapsed as f64 / 1000.0),
      Self::Log(_) => String::from("the log record"),
      Self::Flow(stage) => format!("the flow {}", stage.get_name()),
      Self::Level { name, state } => format!("the level {name} {}", state.get_name()),
    }
  }
}
