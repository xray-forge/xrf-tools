use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

/// Where the renderer's frame threads may run: the render thread and the pool its encode groups record on, which share
/// a frame's trackers and reference counts and pay most for them where those cache lines move between caches.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderThreadAffinity {
  /// On the cores the machine's topology suits: its fastest class's cores under one last-level cache, as one CCD of a
  /// Ryzen with several or a hybrid Intel's performance cores. Anywhere where every core shares one cache and class, or
  /// where those are too few to record a frame on.
  #[default]
  Auto,
  /// Anywhere the operating system schedules them.
  Off,
}
