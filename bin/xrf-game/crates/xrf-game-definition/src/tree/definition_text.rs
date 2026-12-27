use crate::issue::definition_location::DefinitionLocation;

/// Field's value as written, with the location of its last change.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionText {
  pub(crate) text: String,
  /// Whether the last change wrote it in square brackets, which only a list, a position or a colour takes.
  pub(crate) is_bracketed: bool,
  pub(crate) location: DefinitionLocation,
}

impl DefinitionText {
  /// Splits `text` at commas into trimmed items; an empty text has none.
  pub(crate) fn split_items(text: &str) -> Vec<&str> {
    if text.trim().is_empty() {
      return Vec::new();
    }

    text.split(',').map(str::trim).collect()
  }
}
