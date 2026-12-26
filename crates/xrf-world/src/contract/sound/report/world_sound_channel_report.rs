use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Sound channel of the current ambient, with the wait until its next sound.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSoundChannelReport {
  /// The `sound_channels.ltx` section.
  pub channel: String,
  /// Level time until the next sound.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub wait: Duration,
}
