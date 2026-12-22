use std::sync::{Arc, Mutex, PoisonError};

use xrf_renderer_contract::{RenderEventSink, RenderViewportEvent};
use xrf_world::{WorldEventSink, WorldViewportEvent};

/// What an icon renderer hears of its viewport: why it draws nothing, while it does not.
#[derive(Clone, Default)]
pub(crate) struct IconRendererSink {
  failure: Arc<Mutex<Option<String>>>,
}

impl IconRendererSink {
  /// Why nothing is drawn, from a failure until the renderer recovers: told once, however many icons meet it.
  pub(crate) fn get_failure(&self) -> Option<String> {
    self.failure.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }
}

impl RenderEventSink for IconRendererSink {
  fn send(&self, event: RenderViewportEvent) -> bool {
    let failure: Option<String> = match event {
      RenderViewportEvent::Failure { message } => Some(message),
      RenderViewportEvent::Recovery => None,
      // Told of a scene and its frames, which says nothing of a failure standing.
      _ => return true,
    };

    *self.failure.lock().unwrap_or_else(PoisonError::into_inner) = failure;

    true
  }
}

impl WorldEventSink for IconRendererSink {
  fn send(&self, _: WorldViewportEvent) {}
}
