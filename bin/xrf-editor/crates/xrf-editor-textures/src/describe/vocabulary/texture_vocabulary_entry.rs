use serde::Serialize;

/// Value of a descriptor field with its SDK name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureVocabularyEntry {
  /// Number stored in the file.
  pub value: u32,
  /// SDK identifier of the value.
  pub label: String,
}

impl TextureVocabularyEntry {
  /// Pairs each of an enum's named values with its stored number.
  pub(crate) fn of_all<T: Copy + Into<u32>>(named: impl IntoIterator<Item = T>, label: fn(T) -> String) -> Vec<Self> {
    named
      .into_iter()
      .map(|value| Self {
        value: value.into(),
        label: label(value),
      })
      .collect()
  }
}
