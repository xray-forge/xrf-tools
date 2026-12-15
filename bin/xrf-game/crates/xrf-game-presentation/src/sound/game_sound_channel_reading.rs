use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldSoundChannelReport;

/// One sound channel of the ambient playing as agents read it, its wait named with its unit, as
/// [`WorldSoundChannelReport`] keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundChannelReading<'a> {
  /// The `sound_channels.ltx` section.
  pub(crate) channel: &'a str,
  /// Level milliseconds until its next sound.
  #[serde(with = "xrf_units::duration_ms")]
  pub(crate) wait_ms: Duration,
}

impl<'a> GameSoundChannelReading<'a> {
  /// Creates the reading of `channel`.
  pub(crate) fn of(channel: &'a WorldSoundChannelReport) -> Self {
    Self {
      channel: &channel.channel,
      wait_ms: channel.wait,
    }
  }
}
