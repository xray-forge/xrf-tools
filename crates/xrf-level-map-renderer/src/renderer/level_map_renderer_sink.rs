use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use xrf_renderer_contract::{RenderEventSink, RenderViewportEvent};
use xrf_world::{WorldEventSink, WorldViewportEvent};

/// Receives the events of a map renderer's viewport and keeps the current failure and whether the weather plays.
#[derive(Clone, Default)]
pub(crate) struct LevelMapRendererSink {
  failure: Arc<Mutex<Option<String>>>,
  is_weather_playing: Arc<AtomicBool>,
}

impl LevelMapRendererSink {
  /// Returns the reason nothing is drawn, from a failure until the renderer recovers.
  pub(crate) fn get_failure(&self) -> Option<String> {
    self.failure.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  pub(crate) fn is_weather_playing(&self) -> bool {
    self.is_weather_playing.load(Ordering::Acquire)
  }

  /// Forgets the weather of the last level, before another is shown.
  pub(crate) fn forget_weather(&self) {
    self.is_weather_playing.store(false, Ordering::Release);
  }
}

impl RenderEventSink for LevelMapRendererSink {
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

impl WorldEventSink for LevelMapRendererSink {
  fn send(&self, event: WorldViewportEvent) {
    if let WorldViewportEvent::Weather { report } = event {
      self.is_weather_playing.store(report.is_some(), Ordering::Release);
    }
  }
}
