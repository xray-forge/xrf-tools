use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_game_presentation::{GameLayerContext, GameScreenshotAsk, GameScreenshotTaker};
use xrf_renderer_contract::RenderCaptureCopy;

use crate::game_tools_state::GameToolsState;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;

/// The game's screenshot taker in every run (`GameScreenshotTaker`): it reads where the game stands, the tools' state
/// included, into each shot's metadata on the main thread and hands the shot to the writer's thread. The writer stays
/// apart from the tools' state, which only the main thread holds.
pub(crate) struct GameScreenshots {
  writer: GameScreenshotWriter,
  /// The tools' state, read into each shot's metadata.
  tools: Rc<RefCell<GameToolsState>>,
}

impl GameScreenshots {
  /// Creates the taker handing shots to `writer`, reading the tools' `tools` into their metadata.
  pub(crate) fn new(writer: GameScreenshotWriter, tools: Rc<RefCell<GameToolsState>>) -> Self {
    Self { writer, tools }
  }
}

impl GameScreenshotTaker for GameScreenshots {
  /// Takes the shot of the current view: where the game stands read into the metadata now, the frame provided by the
  /// renderer (`GameView::screenshot` for clean, the presented frame with tools) and saved by the writer's thread, or
  /// refused at once when the writer has no room.
  fn take(&self, ask: GameScreenshotAsk, context: &GameLayerContext<'_>) {
    let GameScreenshotAsk { kind, place, reply } = ask;

    // Refused before the renderer is asked, so a burst past the writer's room draws nothing more.
    if let Some(reason) = self.writer.check_room() {
      return GameScreenshotAsk::refuse(&reply, reason);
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
