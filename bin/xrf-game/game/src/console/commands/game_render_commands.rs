use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;

/// The console's commands for what the view's drawing costs, read from the renderer's reports without waiting on its
/// thread.
pub(crate) struct GameRenderCommands;

impl GameRenderCommands {
  /// How far back `frame_times` reads where it is given no span.
  const SPAN: Duration = Duration::from_secs(5);

  /// Puts the render's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "frame_times",
      "[seconds]",
      "the frames drawn over the last seconds, 5 unless given and at most 10: their count, median, p99 and worst",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        let Some(span) = Self::read_span(argument) else {
          return ConsoleAnswer::fail(format!(
            "'{}' is no span: give seconds above 0 and at most 10, as 5",
            argument.unwrap_or_default().trim()
          ));
        };

        state.with_frame_times(|frame_times| Self::describe(frame_times, span))
      },
    ));
  }

  /// The span `argument` names in seconds, `SPAN` where it names none; none for one not above 0 or past what is kept.
  pub(crate) fn read_span(argument: Option<&str>) -> Option<Duration> {
    let Some(text) = argument.map(str::trim).filter(|text| !text.is_empty()) else {
      return Some(Self::SPAN);
    };
    let seconds: f32 = text.parse().ok()?;

    (seconds > 0.0 && seconds <= GameFrameTimes::KEPT.as_secs_f32()).then(|| Duration::from_secs_f32(seconds))
  }

  /// What the frames of the last `span` held in `frame_times` come to, or that none was drawn in it.
  fn describe(frame_times: &Mutex<GameFrameTimes>, span: Duration) -> ConsoleAnswer {
    // Copied under the lock the render thread takes, sorted after it is let go.
    let times: Vec<f32> = frame_times.lock().unwrap_or_else(PoisonError::into_inner).read(span);

    match GameFrameTimesSummary::of(times) {
      Some(summary) => ConsoleAnswer::succeed(vec![summary.describe()]),
      None => ConsoleAnswer::fail(format!(
        "No frame was reported over the last {:.1} s",
        span.as_secs_f32()
      )),
    }
  }
}
