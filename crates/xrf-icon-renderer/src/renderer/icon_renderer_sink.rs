use std::sync::{Arc, Mutex, PoisonError};

use xrf_renderer_contract::{RenderEventSink, RenderViewportEvent};
use xrf_world::{WorldEventSink, WorldViewportEvent};

/// Receives the events of an icon renderer's viewport and keeps the current failure.
#[derive(Clone, Default)]
pub(crate) struct IconRendererSink {
  failure: Arc<Mutex<Option<String>>>,
}

impl IconRendererSink {
  /// Returns the reason nothing is drawn, from a failure until the renderer recovers; the renderer reports it once,
  /// however many icons it affects.
  pub(crate) fn get_failure(&self) -> Option<String> {
    self.failure.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }
}

impl RenderEventSink for IconRendererSink {
  fn send(&self, event: RenderViewportEvent) -> bool {
    let failure: Option<String> = match event {
      RenderViewportEvent::Failure { message } => Some(message),
      RenderViewportEvent::Recovery => None,
      // Scene and frame events do not end a failure.
      _ => return true,
    };

    *self.failure.lock().unwrap_or_else(PoisonError::into_inner) = failure;

    true
  }
}

impl WorldEventSink for IconRendererSink {
  fn send(&self, _: WorldViewportEvent) {}
}
