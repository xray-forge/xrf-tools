use std::ops::Bound;

use xrf_game_definition::{
  DefinitionBounds, DefinitionChoiceValue, DefinitionNumberType, DefinitionValue, DefinitionValueType,
};

/// Number of shots fired by one pull of the trigger.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FireMode {
  Single,
  /// Fixed number of shots, at least two.
  Burst(i8),
  /// Shots for as long as the trigger is held.
  Automatic,
}

impl FireMode {
  /// Shots that a burst takes.
  const BOUNDS: DefinitionBounds = DefinitionBounds {
    min: Bound::Included(2.0),
    max: Bound::Included(i8::MAX as f64),
  };

  /// Returns the shots a pull fires, -1 for automatic.
  pub const fn get_queue_size(self) -> i8 {
    match self {
      Self::Single => 1,
      Self::Burst(shots) => shots,
      Self::Automatic => -1,
    }
  }
}

impl DefinitionValue for FireMode {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::NumberOrChoice {
      number: DefinitionNumberType::I8,
      bounds: Self::BOUNDS,
      choices: &[
        DefinitionChoiceValue {
          name: "single",
          help: "One shot for each pull of the trigger",
        },
        DefinitionChoiceValue {
          name: "automatic",
          help: "Shots while the trigger is held",
        },
      ],
    }
  }

  fn parse(text: &str) -> Result<Self, String> {
    match text {
      "single" => Ok(Self::Single),
      "automatic" => Ok(Self::Automatic),
      _ => text
        .parse()
        .ok()
        .filter(|shots| Self::BOUNDS.contains_stored(f32::from(*shots)))
        .map(Self::Burst)
        .ok_or_else(|| {
          format!(
            "'{text}' is neither 'single', 'automatic' nor a number of shots {}",
            Self::BOUNDS
          )
        }),
    }
  }
}
