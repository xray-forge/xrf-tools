use std::time::Duration;

use crate::scene::level::level_time::LevelTime;
use crate::scene::level::view_time::ViewTime;

/// Returns the level time `seconds` after opening.
pub(crate) fn at(seconds: f64) -> LevelTime {
  LevelTime::new(Duration::from_secs_f64(seconds))
}

/// Creates a view frame at `seconds` whose last frame was at `previous`, if there was one.
pub(crate) fn frame_at(seconds: f64, previous: Option<f64>) -> ViewTime {
  ViewTime {
    now: at(seconds),
    previous: previous.map(at),
  }
}
