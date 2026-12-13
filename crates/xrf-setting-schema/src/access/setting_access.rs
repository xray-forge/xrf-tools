use crate::access::setting_refusal::SettingRefusal;
use crate::access::setting_scalar::SettingScalar;
use crate::access::setting_value::SettingValue;

/// How one setting's value is read and written by keys, for the code `SettingSchema`'s derive generates in other
/// crates: its type's `SettingScalar`, once the keys reach it.
pub struct SettingAccess;

impl SettingAccess {
  /// Refuses keys that go on past a setting: what is left of them once they reach it.
  ///
  /// # Errors
  ///
  /// Returns that the first key left goes past a value.
  pub fn require_leaf(keys: &[&str]) -> Result<(), SettingRefusal> {
    match keys.first() {
      None => Ok(()),
      Some(key) => Err(SettingRefusal::PastValue {
        key: String::from(*key),
      }),
    }
  }

  /// The value of setting `held`, the keys left once they reach it being `keys`.
  ///
  /// # Errors
  ///
  /// Returns why `keys` go on past it.
  pub fn read_scalar<T: SettingScalar>(held: &T, keys: &[&str]) -> Result<Option<SettingValue>, SettingRefusal> {
    Self::require_leaf(keys)?;

    Ok(held.to_setting_value())
  }

  /// Writes `value` into setting `held`, the keys left once they reach it being `keys`.
  ///
  /// # Errors
  ///
  /// Returns why `keys` go on past it or `value` is not one it takes, leaving it as it was.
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
