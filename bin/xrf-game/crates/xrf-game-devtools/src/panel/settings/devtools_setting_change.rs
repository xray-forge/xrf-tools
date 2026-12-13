use xrf_setting_schema::SettingValue;

/// A setting a panel's rows set or unset: its dotted path, as the console writes it, and its typed value, or `None` to
/// unset one its schema says may be unset.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DevtoolsSettingChange {
  pub path: String,
  pub value: Option<SettingValue>,
}
