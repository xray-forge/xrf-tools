use std::sync::{Arc, Mutex, PoisonError};

use xrf_world::{WorldEventSink, WorldViewportEvent, WorldWeatherReport};

/// Receives the world's viewport events on the render thread and keeps the latest weather report.
///
/// Camera poses are ignored, since the game moves its own camera.
pub(crate) struct GameWorldSink {
  /// Latest weather report; `None` before the first and while nothing plays.
  pub(crate) weather: Arc<Mutex<Option<WorldWeatherReport>>>,
}

impl WorldEventSink for GameWorldSink {
  /// Stores a weather report, which arrives at most every 100 ms and only on change.
  fn send(&self, event: WorldViewportEvent) {
    if let WorldViewportEvent::Weather { report } = event {
      *self.weather.lock().unwrap_or_else(PoisonError::into_inner) = report;
    }
  }
}
