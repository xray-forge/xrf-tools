use xrf_setting_schema::SettingValue;

/// What a setting resets to: its value in the preset the settings start from, and what that preset is called.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsSettingReference {
  /// Where the value comes from, as the reset names it (`High preset`).
  pub label: String,
  /// The value, or `None` where the setting is unset there.
  pub value: Option<SettingValue>,
}
