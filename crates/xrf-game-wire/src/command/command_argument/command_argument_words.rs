use serde_json::Value;

use crate::command::command_argument::command_argument::CommandArgument;
use crate::command::command_kind::CommandKind;
use crate::command::values::command_refusal::CommandRefusal;

/// An argument's value read from a console line's words and written back to them, for lines others build.
impl CommandArgument {
  /// How many of the `left` words its value takes: a point's three, the rest of the line's all, one otherwise.
  pub(crate) fn count_words(&self, left: usize) -> usize {
    match self.kind {
      CommandKind::Point { .. } => 3,
      CommandKind::Rest { .. } => left,
      _ => 1,
    }
  }

  /// One value read from the first of `words`, which are not empty and were split from `line`, for `command`.
  ///
  /// # Errors
  ///
  /// Refuses words of another kind or past its bounds; a keyword refuses any other word as past what `command` takes.
  pub(crate) fn read_words(&self, command: &str, words: &[&str], line: &str) -> Result<Value, CommandRefusal> {
    let word: &str = words.first().copied().unwrap_or_default();

    match &self.kind {
      CommandKind::Switch => match word.to_ascii_lowercase().as_str() {
        "on" => Ok(Value::Bool(true)),
        "off" => Ok(Value::Bool(false)),
        _ => Err(CommandRefusal::Switch {
          given: String::from(word),
        }),
      },
      CommandKind::Flag if word == self.name => Ok(Value::Bool(true)),
      CommandKind::Flag => Err(CommandRefusal::Extra {
        command: String::from(command),
        word: String::from(word),
      }),
      CommandKind::Choice { values } => self.check_choice(word, values),
      CommandKind::Whole { min, max } => {
        let whole: i64 = word
          .parse()
          .map_err(|_| self.refuse_kind("a whole number", String::from(word)))?;

        self.check_whole(whole, *min, *max)
      }
      CommandKind::Real { min, max } => self.check_real(self.read_real(word)?, *min, *max),
      CommandKind::Text { most } | CommandKind::Supplied { most, .. } => self.check_text(word, *most, true),
      CommandKind::Rest { most } => {
        // The words are slices of the line, so the first one's place in it is where the rest begins.
        let start: usize = word.as_ptr().addr().saturating_sub(line.as_ptr().addr());

        self.check_text(line.get(start..).unwrap_or_default().trim_end(), *most, false)
      }
      CommandKind::Point { min, max } => match words.get(..3) {
        Some(axes) => self.read_point(axes, *min, *max),
        None => Err(self.refuse_kind("three numbers, x y z", words.join(" "))),
      },
    }
  }

  /// Writes `value`, one it holds, as the words a line gives it: a keyword's name where true and nothing where false.
  pub(crate) fn write_words(&self, value: &Value, words: &mut Vec<String>) {
    match (&self.kind, value) {
      (CommandKind::Switch, Value::Bool(is_on)) => words.push(String::from(if *is_on { "on" } else { "off" })),
      (CommandKind::Flag, Value::Bool(true)) => words.push(String::from(self.name)),
      (CommandKind::Real { .. }, Value::Number(_)) => {
        words.push(Self::format_real(value.as_f64().unwrap_or_default()));
      }
      (CommandKind::Point { .. }, Value::Array(axes)) => {
        words.extend(
          axes
            .iter()
            .map(|axis| Self::format_real(axis.as_f64().unwrap_or_default())),
        );
      }
      (_, Value::String(word)) => words.push(word.clone()),
      (_, Value::Number(whole)) => words.push(whole.to_string()),
      _ => {}
    }
  }

  /// Three axes read as a point, each held to `min` and `max`.
  fn read_point(&self, axes: &[&str], min: f64, max: f64) -> Result<Value, CommandRefusal> {
    axes
      .iter()
      .map(|axis| self.check_real(self.read_real(axis)?, min, max))
      .collect::<Result<Vec<Value>, CommandRefusal>>()
      .map(Value::Array)
  }

  /// `word` read as a number.
  fn read_real(&self, word: &str) -> Result<f64, CommandRefusal> {
    word
      .parse()
      .map_err(|_| self.refuse_kind("a number", String::from(word)))
  }

  /// A number as a line writes it: as the `f32` it was where it was one (`0.1`, not `0.10000000149011612`), else in
  /// full.
  fn format_real(value: f64) -> String {
    let narrow: f32 = value as f32;

    if f64::from(narrow) == value {
      narrow.to_string()
    } else {
      value.to_string()
    }
  }
}
