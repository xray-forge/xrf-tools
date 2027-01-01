use crate::command_real_end::CommandRealEnd;
use crate::values::command_argument_error::CommandArgumentError;

/// Bounds of a real number or of a point's axes, and the precision its type holds.
///
/// An `f32` value is narrowed before its bounds are checked and is written in the shortest form of an `f32`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommandRealBounds {
  pub min: CommandRealEnd,
  pub max: CommandRealEnd,
  /// Whether the values are `f32` rather than `f64`.
  pub is_single: bool,
}

impl CommandRealBounds {
  /// Creates `f64` bounds from `min` to `max`, both included.
  pub fn new(min: f64, max: f64) -> Self {
    Self {
      min: CommandRealEnd::Closed(min),
      max: CommandRealEnd::Closed(max),
      is_single: false,
    }
  }

  /// Returns whether finite `value` is within the bounds.
  pub fn contains(&self, value: f64) -> bool {
    let is_above: bool = match self.min {
      CommandRealEnd::Undeclared => true,
      CommandRealEnd::Closed(min) => value >= min,
      CommandRealEnd::Open(min) => value > min,
    };
    let is_below: bool = match self.max {
      CommandRealEnd::Undeclared => true,
      CommandRealEnd::Closed(max) => value <= max,
      CommandRealEnd::Open(max) => value < max,
    };

    is_above && is_below
  }

  /// Returns `value` in the held precision, narrowed to the nearest `f32` for `f32` values, which may be infinite.
  pub fn hold(&self, value: f64) -> f64 {
    if self.is_single { f64::from(value as f32) } else { value }
  }

  /// Reads `word` in the held precision, parsing an `f32` directly rather than narrowing an `f64`; `None` when it is no
  /// number.
  pub(crate) fn read_word(&self, word: &str) -> Option<f64> {
    if self.is_single {
      word.parse::<f32>().ok().map(f64::from)
    } else {
      word.parse::<f64>().ok()
    }
  }

  /// Formats a held `value` as a word, in its type's shortest form that reads back as the same value.
  pub fn format_word(&self, value: f64) -> String {
    if self.is_single {
      (value as f32).to_string()
    } else {
      value.to_string()
    }
  }

  /// Creates the refusal of `argument`'s value `given`, with `held` its value in the held precision.
  ///
  /// The refusal names only declared ends (`bound above 0`, `bounds 1 to 4`). A value too large for its type, with no
  /// end declared on that side, is refused as a number the type does not hold.
  pub(crate) fn refuse(&self, argument: &'static str, given: String, held: f64) -> CommandArgumentError {
    let passed: CommandRealEnd = if held > 0.0 { self.max } else { self.min };

    if !held.is_finite() && passed == CommandRealEnd::Undeclared {
      return self.refuse_unheld(argument, given);
    }

    match (self.min, self.max) {
      (CommandRealEnd::Undeclared, CommandRealEnd::Undeclared) => self.refuse_unheld(argument, given),
      (min, CommandRealEnd::Undeclared) => CommandArgumentError::Bound {
        argument,
        given,
        bound: self.format_end(min, Some("at least"), "above"),
      },
      (CommandRealEnd::Undeclared, max) => CommandArgumentError::Bound {
        argument,
        given,
        bound: self.format_end(max, Some("at most"), "below"),
      },
      (min, max) => CommandArgumentError::Bounds {
        argument,
        given,
        min: self.format_end(min, None, "above"),
        max: self.format_end(max, None, "below"),
      },
    }
  }

  /// Formats JSON number `value` for a refusal, always as an `f64`, in exponent form when far from 1 (`1e39`).
  pub(crate) fn format_given(value: f64) -> String {
    let is_far: bool = value.is_finite() && value != 0.0 && !(1e-4..1e16).contains(&value.abs());

    if is_far {
      format!("{value:e}")
    } else {
      value.to_string()
    }
  }

  /// Formats a declared end for a refusal in the held precision, in exponent form when far from 1 (`3.4028235e38`).
  fn format_number(&self, value: f64) -> String {
    let is_far: bool = value.is_finite() && value != 0.0 && !(1e-4..1e16).contains(&value.abs());

    match (self.is_single, is_far) {
      (true, true) => format!("{:e}", value as f32),
      (false, true) => format!("{value:e}"),
      _ => self.format_word(value),
    }
  }

  /// Creates the refusal of `given` as a number the type does not hold, such as `1e39` for an `f32`.
  fn refuse_unheld(&self, argument: &'static str, given: String) -> CommandArgumentError {
    CommandArgumentError::Kind {
      argument,
      expected: if self.is_single {
        "a number an f32 holds"
      } else {
        "a finite number"
      },
      given,
    }
  }

  /// Formats `end` for a refusal: after `open` when open (`above 0`), after `closed` when closed and given
  /// (`at least 0`).
  ///
  /// An undeclared end formats as an empty string.
  fn format_end(&self, end: CommandRealEnd, closed: Option<&str>, open: &str) -> String {
    match (end, closed) {
      (CommandRealEnd::Open(value), _) => format!("{open} {}", self.format_number(value)),
      (CommandRealEnd::Closed(value), Some(closed)) => format!("{closed} {}", self.format_number(value)),
      (CommandRealEnd::Closed(value), None) => self.format_number(value),
      (CommandRealEnd::Undeclared, _) => String::new(),
    }
  }
}
