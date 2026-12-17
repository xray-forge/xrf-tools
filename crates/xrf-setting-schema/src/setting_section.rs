use crate::access::setting_value::SettingValue;
use crate::setting_field::SettingField;
use crate::setting_kind::SettingKind;
use crate::setting_node::SettingNode;
use crate::setting_schema::SettingSchema;
use crate::setting_words::SettingWords;

/// Settings as an LTX section holds them: each under a flat key, a group's name before its setting's (`rim_intensity`),
/// its value in its words ([`SettingWords`]).
pub struct SettingSection;

impl SettingSection {
  /// What stands between a group's name and its setting's.
  const SEPARATOR: &'static str = "_";

  /// Every setting of `settings` as its key and value, in declared order.
  pub fn list<S: SettingSchema>(settings: &S) -> Vec<(String, String)> {
    SettingWords::list_entries(settings, Self::SEPARATOR)
  }

  /// Those of `settings` that `start` holds otherwise.
  pub fn list_changes<S: SettingSchema>(settings: &S, start: &S) -> Vec<(String, String)> {
    let start: Vec<(String, String)> = Self::list(start);

    Self::list(settings)
      .into_iter()
      .filter(|entry| !start.contains(entry))
      .collect()
  }

  /// Sets the setting `key` names to `value`; false where `settings` has none so named.
  ///
  /// # Errors
  ///
  /// Returns why it does not take the value. One past its bounds is refused rather than held to them, as a config is
  /// written by someone who should know of it, what the setting held changed all the same.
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
    let asked: Option<SettingValue> =
      SettingWords::parse(field, value).map_err(|refusal| format!("{key}: {refusal}"))?;
    let held: Option<SettingValue> = settings
      .set_setting(&keys, asked.clone())
      .map_err(|refusal| format!("{key}: {refusal}"))?;

    if held == asked {
      Ok(true)
    } else {
      Err(Self::describe_bounds(field, key, value))
    }
  }

  /// Why the setting `key` of `field` does not stand at `value`.
  fn describe_bounds(field: &SettingField, key: &str, value: &str) -> String {
    match &field.kind {
      SettingKind::Number(number) => format!("{key} is {} to {}, not {value}", number.min, number.max),
      SettingKind::List { min, max, .. } => format!("{key} holds numbers from {min} to {max}, not {value}"),
      _ => format!("{key} is never {value}"),
    }
  }
}
