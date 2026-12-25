use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};

/// How many shots one pull of the trigger fires.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FireMode {
  Single,
  /// This many, at least two.
  Burst(i8),
  /// As many as it is held for.
  Automatic,
}

impl FireMode {
  /// The shots a pull fires, -1 for no end.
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
    DefinitionValueType::NumberOrChoice(&[
      DefinitionChoiceValue {
        name: "single",
        help: "One shot a pull",
      },
      DefinitionChoiceValue {
        name: "automatic",
        help: "Shots for as long as the trigger is held",
      },
    ])
  }

  fn parse(text: &str) -> Result<Self, String> {
    match text {
      "single" => Ok(Self::Single),
      "automatic" => Ok(Self::Automatic),
      _ => text
        .parse()
        .ok()
        .filter(|shots| *shots > 1)
        .map(Self::Burst)
        .ok_or_else(|| {
          format!(
            "'{text}' is neither 'single', 'automatic' nor a burst of 2 to {} shots",
            i8::MAX
          )
        }),
    }
  }
}
