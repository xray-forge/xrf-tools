use std::borrow::Cow;
use std::fmt::{Display, Formatter, Result as FormatResult};

use xrf_error::XrfResult;

use crate::value::{LtxValueField, LtxValueParser};

/// Value of a field: a text, a list or a record, the last two nesting.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LtxValue {
  /// Text as written, with any quotes.
  Text(String),
  /// `[head, neck]`.
  List(Vec<Self>),
  /// `{ attribute = health, amount = 0.5 }`, its fields as written, so a name may repeat.
  Record(Vec<LtxValueField>),
}

impl LtxValue {
  /// Characters that start a list or a record.
  const OPENINGS: [char; 2] = ['[', '{'];

  /// Parses the whole text of a field.
  ///
  /// Only a text starting with `[` or `{` is a list or a record; any other is a text, commas and all. Inside either, a
  /// text ends at a comma or a closing bracket that is not in quotes or parentheses.
  ///
  /// # Errors
  ///
  /// Returns a [`Syntax`](xrf_error::XrfError::Syntax) error at the character that does not parse, its message phrased
  /// with the value as its subject.
  pub fn parse(text: &str) -> XrfResult<Self> {
    LtxValueParser::new(text).parse_value()
  }

  /// Returns the items of the value read as a list: those in its brackets, or those a text without brackets has
  /// between commas.
  ///
  /// An empty text has no items, and a record is one item.
  ///
  /// # Errors
  ///
  /// Returns an error when a text does not split, as [`Self::parse`] does for the same items in brackets.
  pub fn to_items(&self) -> XrfResult<Cow<'_, [Self]>> {
    match self {
      Self::Text(text) => LtxValueParser::new(text).parse_items().map(Cow::Owned),
      Self::List(items) => Ok(Cow::Borrowed(items)),
      Self::Record(_) => Ok(Cow::Borrowed(std::slice::from_ref(self))),
    }
  }

  /// Returns `text` as a field holds it: in quotes when it would otherwise start a list or a record.
  ///
  /// A text that already has a quote is returned as it is, since quotes cannot be nested.
  pub fn quote_text(text: &str) -> Cow<'_, str> {
    if text.trim_start().starts_with(Self::OPENINGS) && !text.contains('"') {
      Cow::Owned(format!("\"{text}\""))
    } else {
      Cow::Borrowed(text)
    }
  }

  /// Returns `text` without the pair of quotes around the whole of it, which keep its commas, brackets and `;` from
  /// being syntax.
  ///
  /// # Errors
  ///
  /// Returns the reason a text with any other quote is refused, phrased with the text as its subject.
  pub fn unquote_text(text: &str) -> Result<&str, String> {
    let text: &str = text
      .strip_prefix('"')
      .and_then(|text| text.strip_suffix('"'))
      .unwrap_or(text);

    if text.contains('"') {
      Err(String::from(
        "has a quote that is not one of a pair around the whole text",
      ))
    } else {
      Ok(text)
    }
  }

  /// Writes `items` separated by commas.
  fn write_items(items: &[impl Display], formatter: &mut Formatter<'_>) -> FormatResult {
    for (index, item) in items.iter().enumerate() {
      if index > 0 {
        formatter.write_str(", ")?;
      }

      item.fmt(formatter)?;
    }

    Ok(())
  }
}

impl Display for LtxValue {
  /// Writes the value on one line.
  ///
  /// Texts are written as given, so one with a comma or a bracket and no quotes does not parse back as itself.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    match self {
      Self::Text(text) => formatter.write_str(text),
      Self::List(items) => {
        formatter.write_str("[")?;
        Self::write_items(items, formatter)?;
        formatter.write_str("]")
      }
      Self::Record(fields) => {
        formatter.write_str("{ ")?;
        Self::write_items(fields, formatter)?;
        formatter.write_str(" }")
      }
    }
  }
}
