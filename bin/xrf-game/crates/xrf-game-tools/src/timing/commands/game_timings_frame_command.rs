use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_presentation::{GameFrameTimes, GameFrameTimesSummary};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::timing::commands::game_timings_commands::GameTimingsCommands;

/// Arguments of `timings frame`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameTimingsFrameArguments {
  /// Seconds of frames to summarize, above 0 and at most 10; 5 by default
  #[argument(above = 0.0, max = GameFrameTimes::KEPT.as_secs_f32())]
  pub(crate) seconds: Option<f32>,
}

/// `timings frame [seconds]`: times of the frames drawn over the last seconds, from the renderer's reports.
///
/// The answer also names what the tools draw, because it changes the times.
pub(crate) struct GameTimingsFrameCommand;

impl GameTimingsFrameCommand {
  /// Default time span of the command, also used by the frame readout.
  pub(crate) const SPAN: Duration = Duration::from_secs(5);

  /// Describes the frame times of the last `span`, then the tools' `drawing` lines.
  fn describe(frame_times: &Mutex<GameFrameTimes>, span: Duration, drawing: Vec<String>) -> ConsoleAnswer {
    // Copied under the render thread's lock and sorted after releasing it.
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
  const ABOUT: &'static str = "shows the frames drawn in the last seconds, 5 by default and at most 10: their count, \
    median, p99 and worst times, and 1% low. Also shows what the tools draw into the view and the current debug view, \
    while either changes the picture";

  type Availability = Development;
  type Arguments = GameTimingsFrameArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameTimingsFrameCommand {
  fn run(line: &mut GameToolsLine<'_>, arguments: GameTimingsFrameArguments) -> ConsoleReply {
    // The declared bounds are those of the kept history, so a span past them is refused earlier.
    let span: Option<Duration> = arguments.seconds.map_or(Some(Self::SPAN), GameFrameTimes::check_span);
    let Some(span) = span else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{}' is no span: give seconds above 0 and at most 10",
        arguments.seconds.unwrap_or_default()
      )));
    };
    let drawing: Vec<String> = line.panels.describe_drawn();

    ConsoleReply::Now(
      line
        .console
        .with_frame_times(|frame_times| Self::describe(frame_times, span, drawing)),
    )
  }
}
