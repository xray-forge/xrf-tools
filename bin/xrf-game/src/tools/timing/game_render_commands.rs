use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;
use crate::tools::devtools::game_panels::GamePanels;

/// Console commands for drawing costs, read from renderer reports without waiting on its thread.
pub(crate) struct GameRenderCommands;

impl GameRenderCommands {
  /// Default `frame_times` span.
  pub(crate) const SPAN: Duration = Duration::from_secs(5);

  /// Registers render commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "frame_times",
      "[seconds]",
      "the frames drawn over the last seconds, 5 unless given and at most 10: their count, median, p99 and worst, and \
       what the tools draw into the view and the debug view it shows while either changes it",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        let Some(span) = Self::read_span(argument) else {
          return ConsoleAnswer::fail(format!(
            "'{}' is no span: give seconds above 0 and at most 10, as 5",
            argument.unwrap_or_default().trim()
          ));
        };
        let drawing: Vec<String> = state
          .extensions
          .get::<GamePanels>()
          .map_or_else(Vec::new, GamePanels::describe_drawn);

        state.with_frame_times(|frame_times| Self::describe(frame_times, span, drawing))
      },
    ));
  }

  /// Parses a span in seconds from `argument`, `SPAN` when absent; `None` when not above 0 or past the kept history.
  pub(crate) fn read_span(argument: Option<&str>) -> Option<Duration> {
    let Some(text) = argument.map(str::trim).filter(|text| !text.is_empty()) else {
      return Some(Self::SPAN);
    };
    let seconds: f32 = text.parse().ok()?;

    GameFrameTimes::check_span(seconds)
  }

  /// Describes the frame times of the last `span`, then any tool `drawing` or debug view that affected them, so a
  /// measurement says so.
  fn describe(frame_times: &Mutex<GameFrameTimes>, span: Duration, drawing: Vec<String>) -> ConsoleAnswer {
    // Copied under the lock the render thread takes, sorted after it is let go.
    let times: Vec<f32> = frame_times.lock().unwrap_or_else(PoisonError::into_inner).read(span);

    match GameFrameTimesSummary::of(times) {
      Some(summary) => ConsoleAnswer::succeed(std::iter::once(summary.describe()).chain(drawing).collect()),
      None => ConsoleAnswer::fail(format!(
        "No frame was reported over the last {:.1} s",
        span.as_secs_f32()
      )),
    }
  }
}
