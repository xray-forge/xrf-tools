use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// NVIDIA Reflex mode for the frames of a low-latency window (`RenderWindowHost::is_low_latency`).
///
/// Without Reflex, on another GPU or on Vulkan, or without such a window, every mode acts as `Off`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLowLatency {
  /// No Reflex; the renderer paces the frames itself.
  #[default]
  Off,
  /// Reflex: the driver starts each frame just in time for the GPU, so none waits in a queue.
  On,
  /// Reflex with the GPU kept at its highest clocks, which lowers latency when the CPU limits the frame but uses more
  /// power.
  Boost,
}
