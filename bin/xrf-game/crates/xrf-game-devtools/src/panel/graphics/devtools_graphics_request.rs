use xrf_setting_schema::SettingValue;

/// Graphics panel settings request, applied as the console applies it.
#[derive(Clone, Debug, PartialEq)]
pub enum DevtoolsGraphicsRequest {
  /// Sets the setting at dotted `path`, as the console writes it, to `value`, or unsets it for `None`.
  Setting { path: String, value: Option<SettingValue> },
  /// Turns GPU pass timing on or off.
  GpuTimed { is_timed: bool },
}
