use std::fmt::Write;

use xrf_ltx::{LtxValue, LtxValueField};

/// Text of a definition file as it is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefinitionText {
  text: String,
}

impl DefinitionText {
  /// Steps in a unit that a number is rounded to. It is a tenth of a millimetre, or a tenth of a millisecond.
  const STEPS: f64 = 1e4;
  /// Characters besides letters and digits that a text holds without quotes.
  const PLAIN: [char; 9] = [' ', '_', '-', '.', '\\', ':', '$', '!', '+'];

  /// Returns the content of the file.
  pub fn into_string(self) -> String {
    self.text
  }

  /// Starts the definition `name` of a kind, or its part `part` when that is not empty.
  pub(crate) fn push_header(&mut self, kind: &str, name: &str, part: &str) {
    if !self.text.is_empty() {
      self.text.push('\n');
    }

    // Writing to a `String` never fails.
    let _ = match part {
      "" => writeln!(self.text, "[{kind}.{name}]"),
      _ => writeln!(self.text, "[{kind}.{name}.{part}]"),
    };
  }

  pub(crate) fn push_field(&mut self, path: &str, value: &LtxValue) {
    let _ = writeln!(self.text, "{path} = {value}");
  }

  /// Writes the record at `path`: a line in braces, or the bare field for one alone.
  pub(crate) fn push_record(&mut self, path: &str, mut fields: Vec<LtxValueField>) {
    match fields.len() {
      0 => {}
      1 => {
        let LtxValueField { name, value } = fields.remove(0);

        self.push_field(&format!("{path}.{name}"), &value);
      }
      _ => self.push_field(path, &LtxValue::Record(fields)),
    }
  }

  /// Creates a field of a record.
  pub(crate) fn create_field(name: &str, value: LtxValue) -> LtxValueField {
    LtxValueField {
      name: name.to_owned(),
      value,
    }
  }

  /// Creates a text that reads back as `text`, but for its quotes and line breaks, which a value cannot hold.
  pub(crate) fn create_text(text: &str) -> LtxValue {
    let text: String = text
      .trim()
      .chars()
      .map(|it| match it {
        '"' => '\'',
        it if it.is_control() => ' ',
        it => it,
      })
      .collect();
    let is_plain: bool = !text.is_empty() && text.chars().all(|it| it.is_alphanumeric() || Self::PLAIN.contains(&it));

    LtxValue::Text(if is_plain { text } else { format!("\"{text}\"") })
  }

  /// Creates a list of names.
  pub(crate) fn create_names<'a>(names: impl IntoIterator<Item = &'a String>) -> LtxValue {
    LtxValue::List(names.into_iter().map(|it| Self::create_text(it)).collect())
  }

  /// Creates a number, rounded so that it is short. One that is no number is zero.
  pub(crate) fn create_number(number: f32) -> LtxValue {
    let rounded: f64 = (f64::from(number) * Self::STEPS).round() / Self::STEPS;

    LtxValue::Text(if rounded == 0.0 || !rounded.is_finite() {
      String::from("0")
    } else {
      rounded.to_string()
    })
  }

  /// Creates a list of numbers.
  pub(crate) fn create_numbers(numbers: &[f32]) -> LtxValue {
    LtxValue::List(numbers.iter().map(|it| Self::create_number(*it)).collect())
  }
}
