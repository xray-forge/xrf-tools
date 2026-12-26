use xrf_setting_schema::SettingValue;

/// Value a setting resets to: the one of the preset that the settings start from.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsSettingReference {
  /// Name of the preset, shown on the reset (`High preset`).
  pub label: String,
  /// Value there; `None` when unset.
  pub value: Option<SettingValue>,
}
