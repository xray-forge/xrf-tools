use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

/// NVIDIA Reflex Low Latency for a low-latency window's frames (`RenderWindowHost::is_low_latency`), as NVIDIA's own
/// settings name its modes. Where Reflex is unavailable (another GPU, Vulkan) or no window is low latency, the frames
/// are paced as with it off.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderLowLatency {
  /// The renderer paces the frames itself.
  #[default]
  Off,
  /// The driver starts each frame just in time for the GPU, so none waits queued for it.
  On,
  /// On, with the GPU held at its highest clocks whatever its load: lower latency where the CPU bounds the frame, at
  /// the cost of power.
  Boost,
}
