use serde_json::Value;

use crate::command::command_argument::command_argument::CommandArgument;
use crate::command::command_kind::CommandKind;
use crate::command::command_presence::CommandPresence;
use crate::command::command_real_bounds::CommandRealBounds;
use crate::command::command_signature::CommandSignature;
use crate::command::values::command_refusal::CommandRefusal;

/// The bounds a value read from words or from JSON is held to, one rule for both.
impl CommandArgument {
  /// Its value where it is not given: a keyword's false, a repeated argument's empty list, none for an optional one.
  ///
  /// # Errors
  ///
  /// Refuses a required argument as missing, with `signature`'s usage.
  pub(crate) fn read_absent(&self, signature: &CommandSignature) -> Result<Option<Value>, CommandRefusal> {
    match (self.presence, &self.kind) {
      (_, CommandKind::Flag) => Ok(Some(Value::Bool(false))),
      (CommandPresence::Repeated, _) => Ok(Some(Value::Array(Vec::new()))),
      (CommandPresence::Optional, _) => Ok(None),
      (CommandPresence::Required, _) => Err(CommandRefusal::Missing {
        command: signature.format_name(),
        argument: self.name,
        usage: signature.format_usage(),
      }),
    }
  }

  /// `value` as a whole number from `min` to `max`.
  pub(super) fn check_whole(&self, value: i64, min: i64, max: i64) -> Result<Value, CommandRefusal> {
    if (min..=max).contains(&value) {
      return Ok(Value::from(value));
    }

    Err(self.refuse_whole_bounds(value.to_string(), min, max))
  }

  /// Refuses `given`, a whole number, as past `min` to `max`; one too large for any whole type included.
  pub(super) fn refuse_whole_bounds(&self, given: String, min: i64, max: i64) -> CommandRefusal {
    CommandRefusal::Bounds {
      argument: self.name,
      given,
      min: min.to_string(),
      max: max.to_string(),
    }
  }

  /// `read`, a number as given, then `held` as its type holds it, as a value within `bounds`; a refusal names it as
  /// `given`.
  pub(super) fn check_real(
    &self,
    read: f64,
    bounds: &CommandRealBounds,
    given: String,
  ) -> Result<Value, CommandRefusal> {
    if !read.is_finite() {
      return Err(self.refuse_kind("a finite number", given));
    }

    let held: f64 = bounds.hold(read);

    if held.is_finite() && bounds.contains(held) {
      return Ok(Value::from(held));
    }

    Err(CommandRefusal::Bounds {
      argument: self.name,
      given,
      min: bounds.format_min(),
      max: bounds.format_max(),
    })
  }

  /// `text` as at most `most` characters, and one word, neither blank nor holding a space, where `is_word` says so.
  pub(super) fn check_text(&self, text: &str, most: usize, is_word: bool) -> Result<Value, CommandRefusal> {
    if is_word && (text.is_empty() || text.contains(char::is_whitespace)) {
      return Err(self.refuse_kind("one word", String::from(text)));
    }

    let length: usize = text.chars().count();

    if length > most {
      return Err(CommandRefusal::Length {
        argument: self.name,
        length,
        most,
      });
    }

    Ok(Value::from(text))
  }

  /// `word` as one of a choice's `values`.
  pub(super) fn check_choice(&self, word: &str, values: &'static [&'static str]) -> Result<Value, CommandRefusal> {
    if values.contains(&word) {
      return Ok(Value::from(word));
    }

    Err(CommandRefusal::Choice {
      argument: self.name,
      given: String::from(word),
      values,
    })
  }

  /// Refuses `given` as not `expected`, a value of another kind.
  pub(super) fn refuse_kind(&self, expected: &'static str, given: String) -> CommandRefusal {
    CommandRefusal::Kind {
      argument: self.name,
      expected,
      given,
    }
  }
}
