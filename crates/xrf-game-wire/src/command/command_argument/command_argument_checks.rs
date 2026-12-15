use serde_json::Value;

use crate::command::command_argument::command_argument::CommandArgument;
use crate::command::command_kind::CommandKind;
use crate::command::command_presence::CommandPresence;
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

    Err(CommandRefusal::Bounds {
      argument: self.name,
      given: value.to_string(),
      min: min.to_string(),
      max: max.to_string(),
    })
  }

  /// `value` as a finite number from `min` to `max`.
  pub(super) fn check_real(&self, value: f64, min: f64, max: f64) -> Result<Value, CommandRefusal> {
    if !value.is_finite() {
      return Err(self.refuse_kind("a finite number", value.to_string()));
    }

    if (min..=max).contains(&value) {
      return Ok(Value::from(value));
    }

    Err(CommandRefusal::Bounds {
      argument: self.name,
      given: value.to_string(),
      min: min.to_string(),
      max: max.to_string(),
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
