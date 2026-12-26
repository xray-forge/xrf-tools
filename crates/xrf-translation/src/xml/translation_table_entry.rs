/// Entry of a string table: the id of a `<string>` and the text of its `<text>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TranslationTableEntry {
  pub id: String,
  pub text: String,
}

impl TranslationTableEntry {
  pub(crate) fn new(id: impl Into<String>, text: impl Into<String>) -> Self {
    Self {
      id: id.into(),
      text: text.into(),
    }
  }
}
