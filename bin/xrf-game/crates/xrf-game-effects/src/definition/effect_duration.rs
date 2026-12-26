use std::time::Duration;

use serde::Serialize;
use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};

/// How long an effect lasts once applied, Unreal's `EGameplayEffectDurationType`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectDuration {
  /// Its changes apply once and it is gone: food's satiety, a medkit's health.
  Instant,
  /// Its modifiers hold for this long in real seconds, as X-Ray counts a booster's `boost_time`.
  HasDuration(Duration),
  /// Its modifiers hold until its source takes it off: a worn outfit, an artefact on the belt.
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

  /// Reads a number as the seconds it lasts.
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
