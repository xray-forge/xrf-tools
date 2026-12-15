use serde::de::DeserializeOwned;

use crate::command_real_bounds::CommandRealBounds;
use crate::serde_variants::SerdeVariants;

/// What kind of value a command's argument takes and its bounds, the one rule its words, its JSON and its schema are
/// read and written by.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandKind {
  /// `on` or `off` in a line, in any case; a boolean in JSON.
  Switch,
  /// A word that is its argument's name, true when given and false when left out (`free`, `cut`); a boolean in JSON.
  Flag,
  /// One of a unit enum's variants, by the names serde reads it by: a line's word in any case, as consoles read it,
  /// JSON exactly.
  Choice { values: &'static [&'static str] },
  /// A whole number from `min` to `max`, both taken.
  Whole { min: i64, max: i64 },
  /// A finite number within its bounds.
  Real(CommandRealBounds),
  /// One word of at most `most` characters.
  Text { most: usize },
  /// Three finite numbers, x y z, each within its bounds; an array of three in JSON.
  Point(CommandRealBounds),
  /// One word of the list its host names `list` and knows only at run time (levels, spawns, actions), at most `most`
  /// characters. The host supplies the list's values by that name, and a word is held to them where it lists them now
  /// (`CommandValues::hold_supplied`), else left for the host to check as it uses it.
  Supplied { list: &'static str, most: usize },
  /// The rest of the line as written, at most `most` characters: the escape from typed arguments, always the last.
  Rest { most: usize },
}

impl CommandKind {
  /// The longest word a text or a supplied word takes unless its declaration says.
  pub const LONGEST_WORD: usize = 128;

  /// The longest rest of a line unless its declaration says, in characters: the longest console line the model takes.
  /// A channel carrying lines holds its own line bound at least this long.
  pub const LONGEST_REST: usize = 32_768;

  /// The largest whole number either way, 2^53 - 1: JSON's numbers hold every whole number up to it exactly.
  pub const MOST_WHOLE: i64 = (1 << 53) - 1;

  /// A whole number from `min` to `max`, each held within [`Self::MOST_WHOLE`] either way, so a type's own range
  /// bounds it as JSON can carry it.
  pub fn of_whole(min: i128, max: i128) -> Self {
    let most: i128 = i128::from(Self::MOST_WHOLE);
    let hold = |value: i128| i64::try_from(value.clamp(-most, most)).unwrap_or(Self::MOST_WHOLE);

    Self::Whole {
      min: hold(min),
      max: hold(max),
    }
  }

  /// A choice of the variants of `T`, a unit enum, by the names serde reads it by.
  ///
  /// # Panics
  ///
  /// When serde reads `T` by no variant names: it is no unit enum, a declaration's mistake a signature's test meets.
  pub fn of_choice<T: DeserializeOwned>() -> Self {
    let values: &'static [&'static str] = SerdeVariants::list::<T>();

    assert!(
      !values.is_empty(),
      "{} is a choice's type: a unit enum serde reads by name",
      std::any::type_name::<T>()
    );

    Self::Choice { values }
  }

  /// The words `help <command>` lists for it and completion offers: a switch's and a choice's; none for the rest.
  pub fn list_values(&self) -> &'static [&'static str] {
    match self {
      Self::Switch => &["on", "off"],
      Self::Choice { values } => values,
      _ => &[],
    }
  }
}
