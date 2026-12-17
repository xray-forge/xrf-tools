use std::sync::{Arc, Mutex, PoisonError};

use xrf_renderer_contract::{RenderEventSink, RenderViewportEvent};
use xrf_world::{WorldEventSink, WorldViewportEvent};

/// What an icon renderer hears of its viewport: why it draws nothing, while it does not.
#[derive(Clone, Default)]
pub(crate) struct IconRendererSink {
  failure: Arc<Mutex<Option<String>>>,
}

impl IconRendererSink {
  /// Why nothing is drawn, where the renderer said so since it was last asked.
  pub(crate) fn take_failure(&self) -> Option<String> {
    self.failure.lock().unwrap_or_else(PoisonError::into_inner).take()
  }
}

impl RenderEventSink for IconRendererSink {
  fn send(&self, event: RenderViewportEvent) -> bool {
    if let RenderViewportEvent::Failure { message } = event {
      *self.failure.lock().unwrap_or_else(PoisonError::into_inner) = Some(message);
    }

    true
  }
}

impl WorldEventSink for IconRendererSink {
  fn send(&self, _: WorldViewportEvent) {}
}
