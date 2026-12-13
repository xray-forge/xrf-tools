use xrf_setting_schema::SettingValue;

/// Audio panel request, applied as the console applies it.
#[derive(Clone, Debug, PartialEq)]
pub enum DevtoolsAudioRequest {
  /// Sets the setting at dotted `path`, as the console writes it, to `value`, or unsets it for `None`.
  Setting { path: String, value: Option<SettingValue> },
  /// Loops the named level track, or returns music to the level schedule for `None`.
  Track(Option<String>),
}
