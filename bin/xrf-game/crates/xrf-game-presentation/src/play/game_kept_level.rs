use std::sync::mpsc::{Receiver, TryRecvError};

use xrf_renderer_contract::RenderLoadReport;

use crate::render::game_view::GameView;

/// The level kept loaded beside the one shown, by name, and whether it stands ready: the renderer is asked how far its
/// scene has loaded once a frame, the answer read the next, until it first stands ready, as a kept level is never
/// drawn and so never reported unasked.
pub(crate) struct GameKeptLevel {
  name: String,
  is_ready: bool,
  /// The renderer's answer still to come; `None` while none was asked.
  asked: Option<Receiver<Option<RenderLoadReport>>>,
}

impl GameKeptLevel {
  /// Follows level `name`, just kept loaded, not ready yet.
  pub(crate) fn new(name: &str) -> Self {
    Self {
      name: name.to_owned(),
      is_ready: false,
      asked: None,
    }
  }

  /// Returns the level's name.
  pub(crate) fn get_name(&self) -> &str {
    &self.name
  }

  /// Returns whether it has stood ready, every part of it resident and settled.
  pub(crate) fn is_ready(&self) -> bool {
    self.is_ready
  }

  /// Reads the renderer's last answer through `view`, asking again while it has not stood ready.
  pub(crate) fn follow(&mut self, view: &GameView) {
    if self.is_ready {
      return;
    }

    let answer: Option<Result<Option<RenderLoadReport>, TryRecvError>> = self.asked.as_ref().map(Receiver::try_recv);

    match answer {
      Some(Err(TryRecvError::Empty)) => return,
      Some(Ok(report)) => self.is_ready = report.is_some_and(|report| report.is_ready),
      Some(Err(TryRecvError::Disconnected)) | None => {}
    }

    self.asked = (!self.is_ready).then(|| view.describe_preloaded_load()).flatten();
  }
}
