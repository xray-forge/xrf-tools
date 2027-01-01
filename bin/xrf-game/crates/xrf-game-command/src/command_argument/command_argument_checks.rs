use serde_json::Value;

use crate::command_argument::command_argument::CommandArgument;
use crate::command_kind::CommandKind;
use crate::command_presence::CommandPresence;
use crate::command_real_bounds::CommandRealBounds;
use crate::command_signature::CommandSignature;
use crate::values::command_argument_error::CommandArgumentError;

/// Checks shared by values read from words and from JSON.
impl CommandArgument {
  /// Returns the value of an argument left out: false for a keyword, an empty list for a repeated one, `None` for an
  /// optional one.
  ///
  /// # Errors
  ///
  /// Refuses a required argument as missing, with `signature`'s usage.
  pub(crate) fn read_absent(&self, signature: &CommandSignature) -> Result<Option<Value>, CommandArgumentError> {
    match (self.presence, &self.kind) {
      (_, CommandKind::Flag) => Ok(Some(Value::Bool(false))),
      (CommandPresence::Repeated, _) => Ok(Some(Value::Array(Vec::new()))),
      (CommandPresence::Optional, _) => Ok(None),
      (CommandPresence::Required, _) => Err(CommandArgumentError::Missing {
        command: signature.format_name(),
        argument: self.name,
        usage: signature.format_usage(),
      }),
    }
  }

  /// Checks that `value` is from `min` to `max`, both included.
  pub(super) fn check_whole(&self, value: i64, min: i64, max: i64) -> Result<Value, CommandArgumentError> {
    if (min..=max).contains(&value) {
      return Ok(Value::from(value));
    }

    Err(self.refuse_whole_bounds(value.to_string(), min, max))
  }

  /// Creates the refusal of whole number `given` outside `min` to `max`, also for one too large for `i64`.
  pub(super) fn refuse_whole_bounds(&self, given: String, min: i64, max: i64) -> CommandArgumentError {
    CommandArgumentError::Bounds {
      argument: self.name,
      given,
      min: min.to_string(),
      max: max.to_string(),
    }
  }

  /// Checks that `read`, held in the bounds' precision, is finite and within `bounds`; a refusal quotes it as `given`.
  pub(super) fn check_real(
    &self,
    read: f64,
    bounds: &CommandRealBounds,
    given: String,
  ) -> Result<Value, CommandArgumentError> {
    if !read.is_finite() {
      return Err(self.refuse_kind("a finite number", given));
    }

    let held: f64 = bounds.hold(read);

    if held.is_finite() && bounds.contains(held) {
      return Ok(Value::from(held));
    }

    Err(bounds.refuse(self.name, given, held))
  }

  /// Checks that `text` has at most `most` characters and, when `is_word`, is one non-empty word.
  pub(super) fn check_text(&self, text: &str, most: usize, is_word: bool) -> Result<Value, CommandArgumentError> {
    if is_word && (text.is_empty() || text.contains(char::is_whitespace)) {
      return Err(self.refuse_kind("one word", String::from(text)));
    }

    let length: usize = text.chars().count();

    if length > most {
      return Err(CommandArgumentError::Length {
        argument: self.name,
        length,
        most,
      });
    }

    Ok(Value::from(text))
  }

  /// Finds `word` among a choice's `values` and returns it as the choice spells it, ignoring ASCII case when
  /// `is_any_case`.
  pub(super) fn check_choice(
    &self,
    word: &str,
    values: &'static [&'static str],
    is_any_case: bool,
  ) -> Result<Value, CommandArgumentError> {
    match Self::find_value(values.iter().copied(), word, is_any_case) {
      Some(value) => Ok(Value::from(value)),
      None => Err(CommandArgumentError::Choice {
        argument: self.name,
        given: String::from(word),
        values,
      }),
    }
  }

  /// Finds `word` among the host's `listed` values and returns it as listed, ignoring ASCII case when `is_any_case`.
  pub(crate) fn check_supplied(
    &self,
    word: &str,
    listed: &[String],
    is_any_case: bool,
  ) -> Result<Value, CommandArgumentError> {
    match Self::find_value(listed.iter().map(String::as_str), word, is_any_case) {
      Some(value) => Ok(Value::from(value)),
      None => Err(CommandArgumentError::Supplied {
        argument: self.name,
        given: String::from(word),
        values: listed.to_vec(),
      }),
    }
  }

  /// Finds the value equal to `word`, else, when `is_any_case`, the first that differs only in ASCII case.
  fn find_value<'a>(
    mut values: impl Iterator<Item = &'a str> + Clone,
    word: &str,
    is_any_case: bool,
  ) -> Option<&'a str> {
    let any_case = |value: &&str| is_any_case && value.eq_ignore_ascii_case(word);

    values
      .clone()
      .find(|value| *value == word)
      .or_else(|| values.find(any_case))
  }

  /// Creates the refusal of `given` as a value of another kind than `expected`.
  pub(super) fn refuse_kind(&self, expected: &'static str, given: String) -> CommandArgumentError {
    CommandArgumentError::Kind {
      argument: self.name,
      expected,
      given,
    }
  }
}
