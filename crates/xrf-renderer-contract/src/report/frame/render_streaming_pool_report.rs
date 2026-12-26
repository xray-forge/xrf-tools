use serde::{Deserialize, Serialize};

/// State of a streaming pool (`RenderStreamingPools`), in bytes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderStreamingPoolReport {
  /// Budget of the pool, set or sized from the driver's budget.
  pub size: u64,
  /// Bytes held, in use and released.
  pub held: u64,
  /// Bytes held that no level uses, kept in case a level opens again: textures no scene samples and sectors of released
  /// scenes.
  pub released: u64,
}
