use std::time::Duration;

use serde::Serialize;
use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};

/// Duration of an effect, like Unreal's `EGameplayEffectDurationType`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectDuration {
  /// Changes that apply once, such as the satiety of food or the health of a medkit.
  Instant,
  /// Modifiers that hold for this real time, as X-Ray counts a booster's `boost_time`.
  HasDuration(Duration),
  /// Modifiers that hold until the source takes them off, such as a worn outfit or an artefact on the belt.
  Infinite,
}

impl DefinitionValue for EffectDuration {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::NumberOrChoice(&[
      DefinitionChoiceValue {
        name: "instant",
        help: "It changes what it changes once and is gone",
      },
      DefinitionChoiceValue {
        name: "infinite",
        help: "It lasts until what put it on takes it off",
      },
    ])
  }

  /// Reads a number as a duration in seconds, or one of the two words.
  fn parse(text: &str) -> Result<Self, String> {
    match text {
      "instant" => Ok(Self::Instant),
      "infinite" => Ok(Self::Infinite),
      _ => text
        .parse()
        .ok()
        .and_then(|seconds: f32| Duration::try_from_secs_f32(seconds).ok())
        .filter(|duration| !duration.is_zero())
        .map(Self::HasDuration)
        .ok_or_else(|| format!("'{text}' is neither a number of seconds above 0, 'instant' nor 'infinite'")),
    }
  }
}
