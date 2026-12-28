use std::sync::{Arc, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::Pending;
use xrf_game_presentation::{GameFrameTimes, GameHitchCounts};
use xrf_process::ProcessMemory;
use xrf_renderer_contract::{RenderDeviceReport, RenderFrameReport, RenderMemoryReport};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::read::game_frame_reading::GameFrameReading;
use crate::read::game_frame_section::GameFrameSection;
use crate::timing::commands::game_timings_frame_command::GameTimingsFrameCommand;

/// Arguments of `frame`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlFrameArguments {
  /// Sections to answer, by default all but `groups`, `graph` and `intervals`. `intervals` lists each present interval
  /// of the requested seconds, oldest first
  #[argument(choice)]
  pub(crate) sections: Vec<GameFrameSection>,
  /// Seconds of frame times to summarize and list, 5 by default
  #[argument(above = 0.0, max = GameFrameTimes::KEPT.as_secs_f32())]
  pub(crate) seconds: Option<f32>,
}

/// `frame`: sections of the latest frame report, as the graphics panel shows them, with frame times over the requested
/// seconds.
///
/// Before the first report every field is null, with a reason.
pub(crate) struct GameControlFrameRead;

impl GameControlFrameRead {
  /// Failure when the renderer stopped before it read its allocator.
  const RENDERER_LOST: &'static str = "the renderer did not answer: it stopped before it read its memory";
}

impl CommandDeclaration for GameControlFrameRead {
  const NAME: &'static str = "frame";
  const ABOUT: &'static str = "frame times and the frame report by `sections`; the fields of other sections are `null`";

  type Availability = Release;
  type Arguments = GameControlFrameArguments;
}

impl GameReadDeclaration for GameControlFrameRead {
  /// Reads the requested sections.
  ///
  /// The `memory` section waits for the renderer to walk its allocator, which frame reports leave out, and keeps the
  /// report's totals when no walk comes.
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlFrameArguments) -> GameReadReply {
    let context: &GamePanelContext<'_> = line.context;
    let span: Duration = arguments
      .seconds
      .map_or(GameTimingsFrameCommand::SPAN, Duration::from_secs_f32);
    let sections: Vec<GameFrameSection> = if arguments.sections.is_empty() {
      GameFrameSection::DEFAULT.to_vec()
    } else {
      arguments.sections
    };
    let is_memory_asked: bool = sections.contains(&GameFrameSection::Memory);
    let times: Vec<f32> =
      if sections.contains(&GameFrameSection::Times) || sections.contains(&GameFrameSection::Intervals) {
        // Copied under the render thread's lock and summed after releasing it.
        context
          .frame_times
          .lock()
          .unwrap_or_else(PoisonError::into_inner)
          .read(span)
      } else {
        Vec::new()
      };

    let report: Option<Arc<RenderFrameReport>> = context.frame_report.clone();
    let process: Option<ProcessMemory> = context.process_memory;
    let device: Option<RenderDeviceReport> = context.device.clone();
    let hitches: GameHitchCounts = context.hitches;
    let encode = move |memory: Option<RenderMemoryReport>| {
      GameReadReply::encode(
        &GameFrameReading::of(report.as_deref(), times, process, &sections)
          .with_device(device.as_ref())
          .with_hitches(hitches)
          .with_memory(memory.as_ref()),
      )
    };

    if context.frame_report.is_none() || !is_memory_asked {
      return GameReadReply::Now(encode(None));
    }

    GameReadReply::Later(Pending::new(
      context.memory_view.describe_memory(),
      encode,
      Self::RENDERER_LOST,
    ))
  }
}
