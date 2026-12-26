use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Time each part of a viewport's level took to load, in milliseconds since the level began opening.
///
/// Each is taken in the first frame that sees the part finished, and is `None` until then.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderLoadDurations {
  /// Time until every sector was taken in or failed.
  #[serde(with = "xrf_units::optional_duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<u64>))]
  pub sectors: Option<Duration>,
  /// Time until the model of every spawned object was in the scene.
  #[serde(with = "xrf_units::optional_duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<u64>))]
  pub spawn: Option<Duration>,
  /// Time until the grass was read.
  #[serde(with = "xrf_units::optional_duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<u64>))]
  pub grass: Option<Duration>,
  /// Time until the local lights were read.
  #[serde(with = "xrf_units::optional_duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<u64>))]
  pub lights: Option<Duration>,
  /// Time until the particle systems were read.
  #[serde(with = "xrf_units::optional_duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<u64>))]
  pub particles: Option<Duration>,
  /// Time until everything was resident, textures included; the whole load.
  #[serde(with = "xrf_units::optional_duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<u64>))]
  pub ready: Option<Duration>,
}
