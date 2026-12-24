use crate::issue::definition_location::DefinitionLocation;

/// A field's value as written, and the line that wrote it last.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionText {
  pub(crate) text: String,
  pub(crate) location: DefinitionLocation,
}

impl DefinitionText {
  /// Returns the items of the value read as a list split by commas, trimmed; none for an empty value.
  pub(crate) fn split_items(text: &str) -> Vec<&str> {
    if text.trim().is_empty() {
      return Vec::new();
    }

    text.split(',').map(str::trim).collect()
  }
}
