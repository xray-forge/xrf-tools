use std::time::Duration;

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

/// How long a compile took over the units of one rule.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetRuleTiming {
  /// How many units settled.
  pub units: usize,
  /// Their times summed: work, which runs on many threads at once, not the wall time it took.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// The unit that took longest, none where no unit settled.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<String>))]
  pub slowest: Option<XrayLogicalPath>,
  /// How long it took.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub slowest_duration: Duration,
}

impl AssetRuleTiming {
  /// Counts the unit `asset`, which took `duration` to settle.
  pub(crate) fn count(&mut self, asset: &XrayLogicalPath, duration: Duration) {
    self.units += 1;
    self.duration = self.duration.saturating_add(duration);

    if self.slowest.is_none() || duration > self.slowest_duration {
      self.slowest = Some(asset.clone());
      self.slowest_duration = duration;
    }
  }
}
