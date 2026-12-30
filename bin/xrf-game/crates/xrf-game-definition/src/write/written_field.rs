use xrf_definition::DefinitionSyntax;
use xrf_ltx::LtxValue;

/// Field of a definition being written.
#[derive(Clone, Debug)]
pub(crate) struct WrittenField {
  /// Part whose header the field is under, empty for the definition's own.
  pub(crate) part: String,
  /// Path inside that part.
  pub(crate) name: String,
  pub(crate) text: String,
  /// Whether the field can be left out without changing the definition.
  pub(crate) is_default: bool,
  /// Whether commas split the text.
  pub(crate) is_split: bool,
  /// Whether a record of a list or a named part of a map holds the field directly.
  pub(crate) is_in_record: bool,
}

impl WrittenField {
  /// Returns the path, inside the part, of the record that holds the field directly: `changes.1` for
  /// `changes.1.amount`.
  pub(crate) fn get_record(&self) -> Option<&str> {
    let (record, _) = self.name.rsplit_once('.')?;

    self.is_in_record.then_some(record)
  }

  /// Returns the value as a record holds it, a list in its brackets, or `None` when the text does not split.
  pub(crate) fn to_value(&self) -> Option<LtxValue> {
    let text: LtxValue = LtxValue::Text(self.text.clone());

    if self.is_split {
      DefinitionSyntax::split_items(&text)
        .ok()
        .map(|items| LtxValue::List(items.into_owned()))
    } else {
      Some(text)
    }
  }

  /// Returns the field's whole path in the definition.
  pub(crate) fn get_path(&self) -> String {
    if self.part.is_empty() {
      self.name.clone()
    } else {
      format!("{}.{}", self.part, self.name)
    }
  }

  /// Returns whether the field is inside the part at `path`.
  pub(crate) fn is_in(&self, path: &str) -> bool {
    self
      .get_path()
      .strip_prefix(path)
      .is_some_and(|rest| rest.starts_with('.'))
  }
}
