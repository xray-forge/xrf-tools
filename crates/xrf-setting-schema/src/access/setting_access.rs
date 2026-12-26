use crate::access::setting_refusal::SettingRefusal;
use crate::access::setting_scalar::SettingScalar;
use crate::access::setting_value::SettingValue;

/// Reads and writes one setting's value, for the code the `SettingSchema` derive generates in other crates.
pub struct SettingAccess;

impl SettingAccess {
  /// Refuses keys that continue past a setting.
  ///
  /// # Errors
  ///
  /// Returns [`SettingRefusal::PastValue`] with the first key left.
  fn require_leaf(keys: &[&str]) -> Result<(), SettingRefusal> {
    match keys.first() {
      None => Ok(()),
      Some(key) => Err(SettingRefusal::PastValue {
        key: String::from(*key),
      }),
    }
  }

  /// Reads the value of `held`; `keys` are those left after reaching it.
  ///
  /// # Errors
  ///
  /// Returns an error when any key is left.
  pub fn read_scalar<T: SettingScalar>(held: &T, keys: &[&str]) -> Result<Option<SettingValue>, SettingRefusal> {
    Self::require_leaf(keys)?;

    Ok(held.to_setting_value())
  }

  /// Writes `value` into `held`; `keys` are those left after reaching it.
  ///
  /// # Errors
  ///
  /// Returns an error, leaving `held` unchanged, when any key is left or `held` does not take `value`.
  pub fn write_scalar<T: SettingScalar>(
    held: &mut T,
    keys: &[&str],
    value: Option<SettingValue>,
  ) -> Result<(), SettingRefusal> {
    Self::require_leaf(keys)?;
    *held = T::from_setting_value(value)?;

    Ok(())
  }
}
