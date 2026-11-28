use crate::panel::graphics::developer_setting::DeveloperSetting;

/// What the graphics panel asks of the game's settings, for the game to set as the console sets them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeveloperGraphicsAsk {
  /// A setting set to the text typed for it.
  Setting(DeveloperSetting),
  /// The passes timed on the GPU, or no longer.
  GpuTimed { is_timed: bool },
}
