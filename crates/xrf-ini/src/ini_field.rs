/// Line `key = value` of a section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IniField {
  pub key: String,
  /// Text after `=`, trimmed at both ends and otherwise as written, quotes and line breaks included; empty when only
  /// the key is written.
  pub value: String,
}

impl IniField {
  pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
    Self {
      key: key.into(),
      value: value.into(),
    }
  }

  /// Returns whether a value leaves a double quote open, so a multi-line format reads the next line into it.
  pub fn is_quote_open(value: &str) -> bool {
    value.bytes().filter(|byte| *byte == b'"').count() % 2 == 1
  }
}
