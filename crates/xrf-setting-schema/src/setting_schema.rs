use crate::access::setting_access::SettingAccess;
use crate::access::setting_entry::SettingEntry;
use crate::access::setting_refusal::SettingRefusal;
use crate::access::setting_scalar::SettingScalar;
use crate::access::setting_value::SettingValue;
use crate::setting_field::SettingField;
use crate::setting_kind::SettingKind;
use crate::setting_node::SettingNode;

/// Type whose values are settings: a group of settings, a choice, or a flag. A number is described by the bounds on its
/// field, never by its type.
///
/// Each setting is also read and written as a typed value by its keys, the serialized names leading to it as
/// [`Self::describe`] gives them. A skipped field cannot be reached by keys.
pub trait SettingSchema {
  /// Whether [`Self::describe`] gives a group rather than one setting, which its field has to explain.
  const IS_GROUP: bool;

  fn describe() -> SettingNode;

  /// Clamps every setting to the bounds [`Self::describe`] gives. Flags and choices need none, and skipped fields stay
  /// unchanged.
  fn hold_to_bounds(&mut self) {}

  /// Calls `visit` with the keys and value of each setting under this node in declared order, `None` while unset.
  ///
  /// `keys` holds the prefix put before each setting's own keys, and is restored on return.
  fn visit_settings(&self, keys: &mut Vec<&'static str>, visit: &mut dyn FnMut(&[&'static str], Option<SettingValue>));

  /// Reads the setting at `keys`, `None` while it is unset.
  ///
  /// # Errors
  ///
  /// Returns an error when `keys` name nothing, a group, or a path past a value.
  fn read_setting(&self, keys: &[&str]) -> Result<Option<SettingValue>, SettingRefusal>;

  /// Writes `value` into the setting at `keys` without clamping it, which [`Self::set_setting`] does; `None` unsets an
  /// optional setting.
  ///
  /// # Errors
  ///
  /// Returns an error, leaving the settings unchanged, when `keys` name no setting or it does not take `value`.
  fn write_setting(&mut self, keys: &[&str], value: Option<SettingValue>) -> Result<(), SettingRefusal>;

  /// Lists each setting under this node with its value, in declared order.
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

  /// Sets the setting at `keys`, clamps every setting to its bounds, and returns the value it now holds.
  ///
  /// # Errors
  ///
  /// Returns an error, leaving the settings unchanged, when `keys` name no setting or it does not take `value`.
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
  const IS_GROUP: Self = false;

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
