use crate::access::setting_refusal::SettingRefusal;
use crate::access::setting_value::SettingValue;
use crate::setting_field::SettingField;
use crate::setting_kind::SettingKind;
use crate::setting_node::SettingNode;
use crate::setting_number::SettingNumber;
use crate::setting_schema::SettingSchema;
use crate::setting_words::SettingWords;

/// Settings as flat keys of an LTX section, such as `rim_intensity` for a setting of the group `rim`, with values
/// written by [`SettingWords`].
pub struct SettingSection;

impl SettingSection {
  /// Separator between a group's name and a setting's name.
  const SEPARATOR: &'static str = "_";

  /// Lists every setting as its key and value, in declared order.
  pub fn list<S: SettingSchema>(settings: &S) -> Vec<(String, String)> {
    SettingWords::list_entries(settings, Self::SEPARATOR)
  }

  /// Lists the settings whose value differs from `start`.
  pub fn list_changes<S: SettingSchema>(settings: &S, start: &S) -> Vec<(String, String)> {
    let start: Vec<(String, String)> = Self::list(start);

    Self::list(settings)
      .into_iter()
      .filter(|entry| !start.contains(entry))
      .collect()
  }

  /// Sets the setting named `key`, returning false when there is none.
  ///
  /// # Errors
  ///
  /// Returns an error when the setting does not take the value, or when the value is out of bounds, which still leaves
  /// the setting changed to the clamped value.
  pub fn set<S: SettingSchema>(settings: &mut S, key: &str, value: &str) -> Result<bool, String> {
    let Some(keys) = settings
      .list_settings()
      .into_iter()
      .map(|entry| entry.keys)
      .find(|keys| SettingWords::format_path(keys, Self::SEPARATOR) == key)
    else {
      return Ok(false);
    };
    let described: SettingNode = S::describe();
    let Some(field) = described.find_field(keys.iter().copied()) else {
      return Ok(false);
    };
    let is_within_bounds: bool = SettingWords::parse(field, value)
      .and_then(|value| Self::write(settings, &keys, value).map_err(|refusal| refusal.to_string()))
      .map_err(|reason| format!("{key}: {reason}"))?;

    if is_within_bounds {
      Ok(true)
    } else {
      Err(Self::describe_bounds(field, key, value))
    }
  }

  /// Writes `value`, clamps the settings, and returns whether the value was within bounds.
  ///
  /// Both values are read back from the setting, so a whole number equals the same fraction.
  fn write<S: SettingSchema>(
    settings: &mut S,
    keys: &[&str],
    value: Option<SettingValue>,
  ) -> Result<bool, SettingRefusal> {
    settings.write_setting(keys, value)?;

    let given: Option<SettingValue> = settings.read_setting(keys)?;

    settings.hold_to_bounds();

    Ok(settings.read_setting(keys)? == given)
  }

  /// Describes the bounds of `field` that `value` breaks.
  fn describe_bounds(field: &SettingField, key: &str, value: &str) -> String {
    match &field.kind {
      SettingKind::Number(SettingNumber {
        min, max, is_integer, ..
      }) => {
        let whole: &str = if *is_integer { "a whole number, " } else { "" };

        format!("{key} is {whole}{min} to {max}, not {value}")
      }
      SettingKind::List { min, max, .. } => format!("{key} holds numbers from {min} to {max}, not {value}"),
      _ => format!("{key} is never {value}"),
    }
  }
}
