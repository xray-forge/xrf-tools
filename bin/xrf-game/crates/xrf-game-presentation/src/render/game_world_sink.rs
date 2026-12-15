use std::sync::{Arc, Mutex, PoisonError};

use xrf_world::{WorldEventSink, WorldViewportEvent, WorldWeatherReport};

/// World event sink for the game viewport on the render thread: keeps the latest weather report for the console. Camera
/// poses are ignored, as the loop owns the game camera.
pub(crate) struct GameWorldSink {
  /// Latest weather report; `None` before the first and while nothing plays.
  pub(crate) weather: Arc<Mutex<Option<WorldWeatherReport>>>,
}

impl WorldEventSink for GameWorldSink {
  /// Stores a weather report, sent at most every 100 ms and only on change, with one short lock and a move.
  fn send(&self, event: WorldViewportEvent) {
    if let WorldViewportEvent::Weather { report } = event {
      *self.weather.lock().unwrap_or_else(PoisonError::into_inner) = report;
    }
  }
}
