use crate::command::command_real_end::CommandRealEnd;
use crate::command::values::command_refusal::CommandRefusal;

/// The bounds of a real number or a point's axes and the precision its type holds them in: each end declared, taken
/// itself or open, or left to its type's own range, and whether its values are `f32`s, read and written as `f32` so a
/// value narrows before it is bounded and writes as its type's own shortest form.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommandRealBounds {
  pub min: CommandRealEnd,
  pub max: CommandRealEnd,
  /// Whether its values are `f32`s rather than `f64`s.
  pub is_single: bool,
}

impl CommandRealBounds {
  /// From `min` to `max`, both taken, as `f64`s.
  pub fn new(min: f64, max: f64) -> Self {
    Self {
      min: CommandRealEnd::Closed(min),
      max: CommandRealEnd::Closed(max),
      is_single: false,
    }
  }

  /// Whether `value`, a finite one its type holds, is within them.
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

  /// `value` as its type holds it: narrowed to the nearest `f32` where its values are `f32`s, which may be infinite.
  pub fn hold(&self, value: f64) -> f64 {
    if self.is_single { f64::from(value as f32) } else { value }
  }

  /// `word` read as a number its type holds, an `f32` read as one rather than narrowed from an `f64`; none for a word
  /// that is no number.
  pub(crate) fn read_word(&self, word: &str) -> Option<f64> {
    if self.is_single {
      word.parse::<f32>().ok().map(f64::from)
    } else {
      word.parse::<f64>().ok()
    }
  }

  /// `value`, one it holds, as a line writes it: its type's shortest form that reads back as the same value.
  pub(crate) fn format_word(&self, value: f64) -> String {
    if self.is_single {
      (value as f32).to_string()
    } else {
      value.to_string()
    }
  }

  /// Refuses `argument`'s `given`, `held` as its type holds it, as past them: past its declared ends, naming those
  /// alone (`bound above 0`, `bounds 1 to 4`), or past what its type holds where no end is declared on that side,
  /// naming none.
  pub(crate) fn refuse(&self, argument: &'static str, given: String, held: f64) -> CommandRefusal {
    let passed: CommandRealEnd = if held > 0.0 { self.max } else { self.min };

    if !held.is_finite() && passed == CommandRealEnd::Undeclared {
      return self.refuse_unheld(argument, given);
    }

    match (self.min, self.max) {
      (CommandRealEnd::Undeclared, CommandRealEnd::Undeclared) => self.refuse_unheld(argument, given),
      (min, CommandRealEnd::Undeclared) => CommandRefusal::Bound {
        argument,
        given,
        bound: self.format_end(min, Some("at least"), "above"),
      },
      (CommandRealEnd::Undeclared, max) => CommandRefusal::Bound {
        argument,
        given,
        bound: self.format_end(max, Some("at most"), "below"),
      },
      (min, max) => CommandRefusal::Bounds {
        argument,
        given,
        min: self.format_end(min, None, "above"),
        max: self.format_end(max, None, "below"),
      },
    }
  }

  /// `value`, a JSON number given, as a refusal names it: as given, an `f64` whatever its type holds, in exponent form
  /// where it is far from 1 (`1e39`, which an `f32` narrows past).
  pub(crate) fn format_given(value: f64) -> String {
    let is_far: bool = value.is_finite() && value != 0.0 && !(1e-4..1e16).contains(&value.abs());

    if is_far {
      format!("{value:e}")
    } else {
      value.to_string()
    }
  }

  /// `value`, one of its declared ends, as a refusal names it: as a line writes it, in exponent form where it is far
  /// from 1 (`3.4028235e38`), as its type holds it.
  fn format_number(&self, value: f64) -> String {
    let is_far: bool = value.is_finite() && value != 0.0 && !(1e-4..1e16).contains(&value.abs());

    match (self.is_single, is_far) {
      (true, true) => format!("{:e}", value as f32),
      (false, true) => format!("{value:e}"),
      _ => self.format_word(value),
    }
  }

  /// Refuses `argument`'s `given` as no number its type holds: an `f32` it narrows past, as `1e39` is.
  fn refuse_unheld(&self, argument: &'static str, given: String) -> CommandRefusal {
    CommandRefusal::Kind {
      argument,
      expected: if self.is_single {
        "a number an f32 holds"
      } else {
        "a finite number"
      },
      given,
    }
  }

  /// `end` as a refusal names it: `above 0` where open, as `open` says, else `0`, after `closed` where given
  /// (`at least 0`); nothing for an undeclared end, which no text names.
  fn format_end(&self, end: CommandRealEnd, closed: Option<&str>, open: &str) -> String {
    match (end, closed) {
      (CommandRealEnd::Open(value), _) => format!("{open} {}", self.format_number(value)),
      (CommandRealEnd::Closed(value), Some(closed)) => format!("{closed} {}", self.format_number(value)),
      (CommandRealEnd::Closed(value), None) => self.format_number(value),
      (CommandRealEnd::Undeclared, _) => String::new(),
    }
  }
}
