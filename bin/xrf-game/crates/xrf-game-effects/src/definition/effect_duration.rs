use std::ops::Bound;
use std::time::Duration;

use serde::Serialize;
use xrf_game_definition::{
  DefinitionBounds, DefinitionChoiceValue, DefinitionNumberType, DefinitionValue, DefinitionValueType,
};

/// Duration of an effect, like Unreal's `EGameplayEffectDurationType`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectDuration {
  /// Changes that apply once, such as the satiety of food or the health of a medkit.
  Instant,
  /// Modifiers that hold for this time on the clock the effect names.
  HasDuration(Duration),
  /// Modifiers that hold until the effect is removed.
  Infinite,
}

impl EffectDuration {
  /// Seconds that a duration takes: a millisecond to some thirty years.
  const BOUNDS: DefinitionBounds = DefinitionBounds {
    min: Bound::Included(0.001),
    max: Bound::Included(1_000_000_000.0),
  };
}

impl DefinitionValue for EffectDuration {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::NumberOrChoice {
      number: DefinitionNumberType::F32,
      bounds: Self::BOUNDS,
      choices: &[
        DefinitionChoiceValue {
          name: "instant",
          help: "Makes its changes once, then ends",
        },
        DefinitionChoiceValue {
          name: "infinite",
          help: "Lasts until it is removed",
        },
      ],
    }
  }

  /// Reads a number as a duration in seconds, or one of the two words.
  fn parse(text: &str) -> Result<Self, String> {
    match text {
      "instant" => Ok(Self::Instant),
      "infinite" => Ok(Self::Infinite),
      _ => text
        .parse()
        .ok()
        .filter(|seconds| Self::BOUNDS.contains_stored(*seconds))
        .and_then(|seconds| Duration::try_from_secs_f32(seconds).ok())
        .map(Self::HasDuration)
        .ok_or_else(|| {
          format!(
            "'{text}' is neither a number of seconds {}, 'instant' nor 'infinite'",
            Self::BOUNDS
          )
        }),
    }
  }
}
