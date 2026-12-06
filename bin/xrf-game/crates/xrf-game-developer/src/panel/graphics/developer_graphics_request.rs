use crate::panel::graphics::developer_setting::DeveloperSetting;

/// Graphics panel settings request, applied as the console applies it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeveloperGraphicsRequest {
  /// Sets a setting to its typed text.
  Setting(DeveloperSetting),
  /// Turns GPU pass timing on or off.
  GpuTimed { is_timed: bool },
}
