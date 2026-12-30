use std::time::Duration;

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

/// Time a compile spent on the units of one rule.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetRuleTiming {
  /// Number of units settled.
  pub units: usize,
  /// Sum of the units' times. Units run on many threads at once, so this is not wall time.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Unit that took longest; `None` when no unit settled.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<String>))]
  pub slowest: Option<XrayLogicalPath>,
  /// Time of the slowest unit.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub slowest_duration: Duration,
}

impl AssetRuleTiming {
  /// Adds the unit `asset`, which took `duration` to settle.
  pub(crate) fn count(&mut self, asset: &XrayLogicalPath, duration: Duration) {
    self.units += 1;
    self.duration = self.duration.saturating_add(duration);

    if self.slowest.is_none() || duration > self.slowest_duration {
      self.slowest = Some(asset.clone());
      self.slowest_duration = duration;
    }
  }
}
