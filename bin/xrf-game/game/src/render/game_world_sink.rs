use std::sync::{Arc, Mutex, PoisonError};

use xrf_world::{WorldEventSink, WorldViewportEvent, WorldWeatherReport};

/// What the world publishes of the game's viewport, on the render thread: its weather's report is kept, the latest
/// only, for the console to read on the main thread; its camera's pose is not read, as the game's camera is the loop's.
pub(crate) struct GameWorldSink {
  /// The latest weather report, none before the first and while nothing plays.
  pub weather: Arc<Mutex<Option<WorldWeatherReport>>>,
}

impl WorldEventSink for GameWorldSink {
  /// Keeps a weather report, which the world sends at most every 100 ms and only when it changed: one short lock and a
  /// move, no copy.
  fn send(&self, event: WorldViewportEvent) {
    if let WorldViewportEvent::Weather { report } = event {
      *self.weather.lock().unwrap_or_else(PoisonError::into_inner) = report;
    }
  }
}
