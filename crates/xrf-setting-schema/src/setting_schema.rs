use crate::access::setting_access::SettingAccess;
use crate::access::setting_entry::SettingEntry;
use crate::access::setting_refusal::SettingRefusal;
use crate::access::setting_scalar::SettingScalar;
use crate::access::setting_value::SettingValue;
use crate::setting_field::SettingField;
use crate::setting_kind::SettingKind;
use crate::setting_node::SettingNode;

/// A type whose values are settings, described for whatever edits them (the editor's page, the game's panel and
/// console): a group of settings, a choice, or a flag. Derived (`#[derive(SettingSchema)]`) where each field's bounds
/// stand beside it; a number is described by the bounds on its field, never by its type.
///
/// Each setting it describes is also read and written as a typed value by its keys: from this node down, each a
/// group's serialized name as [`Self::describe`] names it, so the keys finding a field in the description find its
/// value here. A setting skipped from the description is no setting here either.
pub trait SettingSchema {
  fn describe() -> SettingNode;

  /// Hold every setting to the bounds [`Self::describe`] gives it, as an editor of them holds what it stores, so a
  /// value sent from elsewhere is used as that editor would show it. A flag or a choice is held by its type already,
  /// and what the settings do not set is left as it is.
  fn hold_to_bounds(&mut self) {}

  /// Calls `visit` with the keys of each setting under this node, `keys` before them, and the value it holds, none
  /// while unset, in the order the type declares them. `keys` is as it was once this returns.
  fn visit_settings(&self, keys: &mut Vec<&'static str>, visit: &mut dyn FnMut(&[&'static str], Option<SettingValue>));

  /// The value the setting at `keys` holds, none while it is unset.
  ///
  /// # Errors
  ///
  /// Returns why `keys` name no setting: nothing, a group, or a path past a value.
  fn read_setting(&self, keys: &[&str]) -> Result<Option<SettingValue>, SettingRefusal>;

  /// Writes `value` into the setting at `keys` as given, none unsetting one that may be unset; held to no bounds, which
  /// [`Self::set_setting`] holds it to.
  ///
  /// # Errors
  ///
  /// Returns why `keys` name no setting or `value` is not one it takes, leaving the settings as they were.
  fn write_setting(&mut self, keys: &[&str], value: Option<SettingValue>) -> Result<(), SettingRefusal>;

  /// Lists each setting under this node and its value, in the order the type declares them.
  fn list_settings(&self) -> Vec<SettingEntry> {
    let mut entries: Vec<SettingEntry> = Vec::new();

    self.visit_settings(&mut Vec::new(), &mut |keys, value| {
      entries.push(SettingEntry {
        keys: keys.to_vec(),
        value,
      });
    });

    entries
  }

  /// Sets the setting at `keys` to `value`, holds every setting to its bounds, and returns the value it now holds.
  ///
  /// # Errors
  ///
  /// Returns why `keys` name no setting or `value` is not one it takes, leaving the settings as they were.
  fn set_setting(
    &mut self,
    keys: &[&str],
    value: Option<SettingValue>,
  ) -> Result<Option<SettingValue>, SettingRefusal> {
    self.write_setting(keys, value)?;
    self.hold_to_bounds();

    self.read_setting(keys)
  }
}

impl SettingSchema for bool {
  fn describe() -> SettingNode {
    SettingNode::Field(SettingField::from(SettingKind::Flag))
  }

  fn visit_settings(&self, keys: &mut Vec<&'static str>, visit: &mut dyn FnMut(&[&'static str], Option<SettingValue>)) {
    visit(keys, self.to_setting_value());
  }

  fn read_setting(&self, keys: &[&str]) -> Result<Option<SettingValue>, SettingRefusal> {
    SettingAccess::read_scalar(self, keys)
  }

  fn write_setting(&mut self, keys: &[&str], value: Option<SettingValue>) -> Result<(), SettingRefusal> {
    SettingAccess::write_scalar(self, keys, value)
  }
}
