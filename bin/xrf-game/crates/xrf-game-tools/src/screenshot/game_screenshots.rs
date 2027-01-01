use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_game_presentation::{GameLayerContext, GameScreenshotRequest, GameScreenshotTaker};
use xrf_renderer_contract::RenderCaptureCopy;

use crate::game_tools_state::GameToolsState;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;

/// Screenshot taker of every run (`GameScreenshotTaker`).
///
/// It reads the metadata on the main thread, which holds the tools' state, and sends the shot to the writer thread.
pub(crate) struct GameScreenshots {
  writer: GameScreenshotWriter,
  /// Tools' state, for the metadata of each shot.
  tools: Rc<RefCell<GameToolsState>>,
}

impl GameScreenshots {
  /// Creates the taker over `writer`, reading the tools' state `tools` for metadata.
  pub(crate) fn new(writer: GameScreenshotWriter, tools: Rc<RefCell<GameToolsState>>) -> Self {
    Self { writer, tools }
  }
}

impl GameScreenshotTaker for GameScreenshots {
  /// Takes a shot of the current view, reading its metadata now and leaving the frame and the file to the renderer and
  /// the writer.
  ///
  /// A clean shot renders the world alone (`GameView::screenshot`), a tools shot copies the presented frame. The shot
  /// is refused at once when the writer has no room.
  fn take(&self, request: GameScreenshotRequest, context: &GameLayerContext<'_>) {
    let GameScreenshotRequest { kind, place, reply } = request;

    // Refused before the renderer is asked for a frame.
    if let Some(reason) = self.writer.check_room() {
      return GameScreenshotRequest::refuse(&reply, reason);
    }

    let asked: Instant = Instant::now();
    let metadata: GameScreenshotMetadata = GameScreenshotMetadata::of(
      &GamePresentationStatus::read(context, &self.tools.borrow(), asked),
      context.view.get_frame_report().as_deref(),
      kind,
    );
    let frame: Receiver<XrfResult<RenderCaptureCopy>> = if kind.is_tools() {
      context.view.capture()
    } else {
      context.view.screenshot()
    };

    self.writer.write(GameScreenshotJob {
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
