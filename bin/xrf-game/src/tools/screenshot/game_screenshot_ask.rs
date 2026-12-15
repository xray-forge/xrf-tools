use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_renderer_contract::RenderCapture;

use crate::console::game_console_deferred::GameConsoleDeferred;
use crate::layer::game_layer_context::GameLayerContext;
use crate::tools::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::tools::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::tools::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::tools::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::tools::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::tools::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::tools::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::tools::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::tools::screenshot::game_screenshot_writer::GameScreenshotWriter;

/// Screenshot request to play: kind, filing place and the reply channel for the result. A console line leaves it to
/// play as deferred work; the bridge's capture takes it at once.
#[derive(Debug)]
pub(crate) struct GameScreenshotAsk {
  /// Picture content.
  pub kind: GameScreenshotKind,
  /// Filing place.
  pub place: GameScreenshotPlace,
  /// Reply channel for the written file or the reason none was.
  pub reply: Sender<GameScreenshotAnswer>,
}

impl GameScreenshotAsk {
  /// Refusal of a game assembled without the screenshot writer.
  pub(crate) const NOT_BUILT_IN: &'static str = "the screenshot writer is not built in this game";

  /// Takes the shot of the current view, answered once the writer the game is assembled with saves it, or at once with
  /// why not. The renderer provides the frame (`GameView::screenshot` for clean, the presented frame with tools) and the
  /// writer saves it, so the main thread never waits; nothing reaches the loop.
  pub(crate) fn take(self, context: &GameLayerContext<'_>) {
    let Self { kind, place, reply } = self;
    let Some(writer) = context.extensions.get::<GameScreenshotWriter>() else {
      return GameScreenshotWriter::refuse(&reply, String::from(Self::NOT_BUILT_IN));
    };

    // Refused before the renderer is asked, so a burst past the writer's room draws nothing more.
    if let Some(reason) = writer.check_room() {
      return GameScreenshotWriter::refuse(&reply, reason);
    }

    let asked: Instant = Instant::now();
    let metadata: GameScreenshotMetadata = GameScreenshotMetadata::of(
      &GamePresentationStatus::read(context, asked),
      context.view.get_frame_report().as_deref(),
      kind,
    );
    let frame: Receiver<XrfResult<RenderCapture>> = if kind.is_tools() {
      context.view.capture()
    } else {
      context.view.screenshot()
    };

    writer.write(GameScreenshotJob {
      frame,
      name: GameScreenshotName {
        place,
        time: GameScreenshotTime::read_local(),
        level: metadata.level.clone(),
      },
      metadata,
      asked,
      reply,
    });
  }
}

impl GameConsoleDeferred for GameScreenshotAsk {
  /// Takes the shot (`take`).
  fn apply(self: Box<Self>, context: &mut GameLayerContext<'_>) {
    self.take(context);
  }
}
