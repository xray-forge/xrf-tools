use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Transition from a viewport's current weather to a new one.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WorldWeatherTransition {
  /// Immediate, as for the first weather of a level.
  #[default]
  Cut,
  /// Short, as for an edit of a keyframe set by hand.
  Ease,
  /// Slow, as for a change of cycle.
  Fade,
}

impl WorldWeatherTransition {
  /// Returns the real time the transition takes.
  pub fn get_duration(self) -> Duration {
    match self {
      Self::Cut => Duration::ZERO,
      Self::Ease => Duration::from_millis(250),
      Self::Fade => Duration::from_millis(1500),
    }
  }
}
