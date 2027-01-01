use serde::de::DeserializeOwned;

use crate::command_real_bounds::CommandRealBounds;
use crate::serde_variants::SerdeVariants;

/// Kind of value an argument takes, with its bounds, used for its words, JSON and schema.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandKind {
  /// `on` or `off` in a line, in any case; a boolean in JSON.
  Switch,
  /// Word equal to the argument's name, true when given and false when left out (`free`, `cut`); a boolean in JSON.
  Flag,
  /// Variant of a unit enum, by its serde name: any ASCII case in a line, exact in JSON.
  Choice { values: &'static [&'static str] },
  /// Whole number from `min` to `max`, both included.
  Whole { min: i64, max: i64 },
  /// Finite number within its bounds.
  Real(CommandRealBounds),
  /// One word of at most `most` characters.
  Text { most: usize },
  /// Three finite numbers, x y z, each within the bounds; an array of three in JSON.
  Point(CommandRealBounds),
  /// One word of at most `most` characters from the host's list named `list`, known only at run time (levels, spawns,
  /// actions).
  ///
  /// `CommandValues::hold_supplied` checks the word against the listed values. When the host lists none, the command
  /// checks the word itself.
  Supplied { list: &'static str, most: usize },
  /// Rest of the line as written, at most `most` characters; always the last argument.
  Rest { most: usize },
}

impl CommandKind {
  /// Default limit of a text or supplied word, in characters.
  pub const LONGEST_WORD: usize = 128;

  /// Default limit of a rest of line, in characters; a channel that carries lines must accept at least this length.
  pub const LONGEST_REST: usize = 32_768;

  /// Largest whole number either way, 2^53 - 1, up to which JSON numbers are exact.
  pub const MOST_WHOLE: i64 = (1 << 53) - 1;

  /// Creates a whole number kind from `min` to `max`, each clamped to [`Self::MOST_WHOLE`] either way.
  pub fn of_whole(min: i128, max: i128) -> Self {
    let most: i128 = i128::from(Self::MOST_WHOLE);
    let hold = |value: i128| i64::try_from(value.clamp(-most, most)).unwrap_or(Self::MOST_WHOLE);

    Self::Whole {
      min: hold(min),
      max: hold(max),
    }
  }

  /// Creates a choice of the variants of unit enum `T`, by the names serde reads.
  ///
  /// # Panics
  ///
  /// Panics when serde reads `T` by no variant names, so `T` is not an enum.
  pub fn of_choice<T: DeserializeOwned>() -> Self {
    let values: &'static [&'static str] = SerdeVariants::list::<T>();

    assert!(
      !values.is_empty(),
      "{} is a choice's type: a unit enum serde reads by name",
      std::any::type_name::<T>()
    );

    Self::Choice { values }
  }

  /// Returns whether its values are numbers, one a word.
  pub(crate) fn is_number(&self) -> bool {
    matches!(self, Self::Whole { .. } | Self::Real(_))
  }

  /// Lists the fixed values for `help <command>` and completion: those of a switch or a choice, empty for other kinds.
  pub fn list_values(&self) -> &'static [&'static str] {
    match self {
      Self::Switch => &["on", "off"],
      Self::Choice { values } => values,
      _ => &[],
    }
  }
}
