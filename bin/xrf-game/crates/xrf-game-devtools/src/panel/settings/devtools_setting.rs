use xrf_setting_schema::{SettingField, SettingValue};

use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;
use crate::panel::settings::devtools_setting_choice::DevtoolsSettingChoice;
use crate::panel::settings::devtools_setting_reference::DevtoolsSettingReference;

/// Game setting as the graphics and audio panels show and edit it: its dotted path as the console writes it
/// (`view.shadows.resolution`), its typed value, and what its schema says it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsSetting {
  pub path: String,
  /// Its value, or `None` while unset, which only one its schema says may be unset is.
  pub value: Option<SettingValue>,
  /// What it resets to.
  pub reference: DevtoolsSettingReference,
  /// What its schema says it takes, drawn as a switch, slider, list or value per entry.
  pub field: SettingField,
  /// The words a choice or a supplied choice takes, each with its label, as the host lists them: empty for any other
  /// kind, and for a supplied choice whose host lists none, which shows its value as text.
  pub choices: Vec<DevtoolsSettingChoice>,
}

impl DevtoolsSetting {
  /// Returns whether it holds another value than the one it resets to.
  pub(crate) fn is_changed(&self) -> bool {
    self.value != self.reference.value
  }

  /// Returns the number it holds; `None` for one unset or of another kind.
  pub(crate) fn get_number(&self) -> Option<f32> {
    match self.value {
      Some(SettingValue::Whole(value)) => Some(value as f32),
      Some(SettingValue::Fraction(value)) => Some(value),
      _ => None,
    }
  }

  /// Returns the text it shows.
  pub(crate) fn format_shown(&self) -> String {
    self.format_value(self.value.as_ref())
  }

  /// Returns `value` as it shows one: a choice by its label, or its none word for `None`.
  pub(crate) fn format_value(&self, value: Option<&SettingValue>) -> String {
    match value {
      None => self.field.none.clone().unwrap_or_default(),
      Some(SettingValue::Flag(is_on)) => is_on.to_string(),
      Some(SettingValue::Whole(value)) => value.to_string(),
      Some(SettingValue::Fraction(value)) => value.to_string(),
      Some(SettingValue::Choice(word)) => self
        .choices
        .iter()
        .find(|choice| choice.word == *word)
        .map_or_else(|| word.clone(), |choice| choice.label.clone()),
      Some(SettingValue::List(entries)) => entries.iter().map(f32::to_string).collect::<Vec<String>>().join(", "),
    }
  }

  /// Creates the change setting it to `value`.
  pub(crate) fn create_change(&self, value: SettingValue) -> DevtoolsSettingChange {
    DevtoolsSettingChange {
      path: self.path.clone(),
      value: Some(value),
    }
  }

  /// Creates the change unsetting it, as only one its schema says may be unset takes.
  pub(crate) fn create_unset(&self) -> DevtoolsSettingChange {
    DevtoolsSettingChange {
      path: self.path.clone(),
      value: None,
    }
  }

  /// Creates the change setting it back to its reference's value, which may be unset.
  pub(crate) fn create_reset(&self) -> DevtoolsSettingChange {
    DevtoolsSettingChange {
      path: self.path.clone(),
      value: self.reference.value.clone(),
    }
  }
}
