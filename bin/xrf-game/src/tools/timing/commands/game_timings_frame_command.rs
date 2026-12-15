use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::timing::commands::game_timings_commands::GameTimingsCommands;

/// What `timings frame` takes: the seconds of frames to read back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameTimingsFrameArguments {
  /// The seconds of frames to read back, above 0 and at most the 10 kept; 5 unless given
  #[argument(above = 0.0, max = GameFrameTimes::KEPT.as_secs_f32())]
  pub(crate) seconds: Option<f32>,
}

/// `timings frame [seconds]`, a verb of the timings group: the frames drawn over the last seconds, read from renderer
/// reports without waiting on its thread, and what the tools draw that changes them.
pub(crate) struct GameTimingsFrameCommand;

impl GameTimingsFrameCommand {
  /// The span read back unless given, here, in the status read's frame and in the readout.
  pub(crate) const SPAN: Duration = Duration::from_secs(5);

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

impl CommandDeclaration for GameTimingsFrameCommand {
  const NAME: &'static str = "frame";
  const GROUP: Option<&'static str> = Some(GameTimingsCommands::TIMINGS);
  const ABOUT: &'static str = "the frames drawn over the last seconds, 5 unless given and at most 10: their count, \
    median, p99 and worst, and what the tools draw into the view and the debug view it shows while either changes it";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameTimingsFrameArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameTimingsFrameCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameTimingsFrameArguments) -> ConsoleReply {
    // The declared bounds are the kept history's, so a span past them is refused before here.
    let span: Option<Duration> = arguments.seconds.map_or(Some(Self::SPAN), GameFrameTimes::check_span);
    let Some(span) = span else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{}' is no span: give seconds above 0 and at most 10",
        arguments.seconds.unwrap_or_default()
      )));
    };
    let drawing: Vec<String> = state
      .extensions
      .get::<GamePanels>()
      .map_or_else(Vec::new, GamePanels::describe_drawn);

    ConsoleReply::Now(state.with_frame_times(|frame_times| Self::describe(frame_times, span, drawing)))
  }
}
