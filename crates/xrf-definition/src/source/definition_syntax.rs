use std::borrow::Cow;

use xrf_error::XrfError;
use xrf_ltx::LtxValue;

/// Syntax of a field's value: LTX with lists and records, which X-Ray's configs do not have.
///
/// Every error is phrased with the field as its subject.
pub struct DefinitionSyntax;

impl DefinitionSyntax {
  /// Parses `text`, the whole value of a field.
  ///
  /// # Errors
  ///
  /// Returns the reason it does not parse.
  pub(crate) fn parse(text: &str) -> Result<LtxValue, String> {
    LtxValue::parse(text).map_err(Self::describe)
  }

  /// Returns the items of `value` read as a list, with its brackets or without.
  ///
  /// # Errors
  ///
  /// Returns the reason a text does not split.
  pub fn split_items(value: &LtxValue) -> Result<Cow<'_, [LtxValue]>, String> {
    value.to_items().map_err(Self::describe)
  }

  /// Returns the items of `value` read as a list of texts.
  ///
  /// # Errors
  ///
  /// Returns the reason a text does not split, or that an item is a list or a record.
  pub fn split_texts(value: &LtxValue) -> Result<Vec<String>, String> {
    Self::split_items(value)?
      .iter()
      .map(|item| match item {
        LtxValue::Text(text) => Ok(text.clone()),
        item => Err(format!("holds '{item}' in its list, which takes plain values alone")),
      })
      .collect()
  }

  /// Returns the message of `error` without its place in the value, since an issue names the line and the field.
  fn describe(error: XrfError) -> String {
    match error {
      XrfError::Syntax { message, .. } => message,
      error => error.to_string(),
    }
  }
}
