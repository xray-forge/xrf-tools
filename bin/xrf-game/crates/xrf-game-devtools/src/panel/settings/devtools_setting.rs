use xrf_setting_schema::{SettingChoice, SettingField, SettingKind, SettingValue};

use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;
use crate::panel::settings::devtools_setting_choice::DevtoolsSettingChoice;
use crate::panel::settings::devtools_setting_reference::DevtoolsSettingReference;

/// Game setting that a panel shows and edits: its dotted path as the console writes it (`view.shadows.resolution`), its
/// typed value, and its schema.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsSetting {
  pub path: String,
  /// Current value; `None` while unset, which only some schemas allow.
  pub value: Option<SettingValue>,
  /// Value a reset returns to.
  pub reference: DevtoolsSettingReference,
  /// Schema of the accepted values, which selects the control.
  pub field: SettingField,
  /// Words that a choice or a supplied choice accepts, with their labels. Empty for any other kind, and for a supplied
  /// choice whose words the game has not listed, which shows as text.
  pub choices: Vec<DevtoolsSettingChoice>,
}

impl DevtoolsSetting {
  /// Returns whether the value differs from the one a reset returns to.
  pub(crate) fn is_changed(&self) -> bool {
    self.value != self.reference.value
  }

  /// Returns the number held; `None` when unset or of another kind.
  pub(crate) fn get_number(&self) -> Option<f32> {
    match self.value {
      Some(SettingValue::Whole(value)) => Some(value as f32),
      Some(SettingValue::Fraction(value)) => Some(value),
      _ => None,
    }
  }

  /// Formats the setting's explanation, with a line for each value of a choice.
  pub(crate) fn format_about(&self) -> String {
    let mut lines: Vec<String> = vec![self.field.about.clone()];

    if let SettingKind::Choice { values } = &self.field.kind {
      lines.extend(
        values
          .iter()
          .map(|SettingChoice { value, about }| format!("{} - {about}", self.format_word(value))),
      );
    }

    lines.join("\n")
  }

  /// Formats the current value as shown.
  pub(crate) fn format_shown(&self) -> String {
    self.format_value(self.value.as_ref())
  }

  /// Formats `value` as this setting shows it: a choice by its label, and `None` by the none word.
  pub(crate) fn format_value(&self, value: Option<&SettingValue>) -> String {
    match value {
      None => self.field.none.clone().unwrap_or_default(),
      Some(SettingValue::Flag(is_on)) => is_on.to_string(),
      Some(SettingValue::Whole(value)) => value.to_string(),
      Some(SettingValue::Fraction(value)) => value.to_string(),
      Some(SettingValue::Choice(word)) => self.format_word(word),
      Some(SettingValue::List(entries)) => entries.iter().map(f32::to_string).collect::<Vec<String>>().join(", "),
    }
  }

  /// Formats a choice's `word` by its label, or as it is when no choice lists it.
  fn format_word(&self, word: &str) -> String {
    self
      .choices
      .iter()
      .find(|choice| choice.word == word)
      .map_or_else(|| word.to_owned(), |choice| choice.label.clone())
  }

  /// Creates the change to `value`.
  pub(crate) fn create_change(&self, value: SettingValue) -> DevtoolsSettingChange {
    DevtoolsSettingChange {
      path: self.path.clone(),
      value: Some(value),
    }
  }

  /// Creates the change that unsets the setting, for a schema that allows it.
  pub(crate) fn create_unset(&self) -> DevtoolsSettingChange {
    DevtoolsSettingChange {
      path: self.path.clone(),
      value: None,
    }
  }

  /// Creates the change back to the reference's value, which may be unset.
  pub(crate) fn create_reset(&self) -> DevtoolsSettingChange {
    DevtoolsSettingChange {
      path: self.path.clone(),
      value: self.reference.value.clone(),
    }
  }
}
