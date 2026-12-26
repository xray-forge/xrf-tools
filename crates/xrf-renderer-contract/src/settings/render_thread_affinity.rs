use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Cores that the renderer's frame threads may run on: the render thread and the pool that records encode groups.
///
/// These threads share a frame's trackers and reference counts, which cost most when their cache lines move between
/// caches.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderThreadAffinity {
  /// The fastest class of cores under one last-level cache, such as one CCD of a Ryzen or the performance cores of a
  /// hybrid Intel.
  ///
  /// There is no restriction when all cores share one cache and class, or when those cores are too few to record a
  /// frame.
  #[default]
  Auto,
  /// No restriction.
  Off,
}
