use serde::{Deserialize, Serialize};

/// Text of one translation: a single line, or several lines joined on build.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(untagged)]
pub enum TranslationVariant {
  String(String),
  MultiString(Vec<String>),
}

impl TranslationVariant {
  /// Two literal characters the engine's UI reads as a line break in a string table.
  pub const LINE_BREAK: &str = "\\n";

  /// Splits a string table value into its lines, or keeps it as one string when it has no break.
  ///
  /// Lossless: [`Self::to_single_line`] joins the lines back to the same bytes.
  pub fn from_table_text(text: &str) -> Self {
    if text.contains(Self::LINE_BREAK) {
      return Self::MultiString(text.split(Self::LINE_BREAK).map(String::from).collect());
    }

    Self::String(text.to_owned())
  }

  /// Renders the value as the single line a string table holds, joining several lines with [`Self::LINE_BREAK`].
  pub fn to_single_line(&self) -> String {
    match self {
      Self::String(value) => value.clone(),
      Self::MultiString(values) => values.join(Self::LINE_BREAK),
    }
  }
}
