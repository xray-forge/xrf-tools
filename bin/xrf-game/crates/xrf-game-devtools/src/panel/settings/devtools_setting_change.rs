use xrf_setting_schema::SettingValue;

/// Change of a setting made in a panel's rows: its dotted path as the console writes it, and its typed value, or `None`
/// to unset it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DevtoolsSettingChange {
  pub path: String,
  pub value: Option<SettingValue>,
}
