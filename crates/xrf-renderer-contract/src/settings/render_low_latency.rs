use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Low latency mode of the frames of a low-latency window (`RenderWindowHost::is_low_latency`).
///
/// It shortens the time from input to screen by starting each frame just in time for the GPU, so that none waits in a
/// queue: by NVIDIA Reflex where the driver has it, and by the renderer's own timing on any other GPU. Without such a
/// window every mode acts as `Off`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLowLatency {
  /// Each frame starts as soon as it can, so one may wait for the GPU.
  #[default]
  Off,
  /// Each frame starts just in time for the GPU.
  On,
  /// As `On`, with Reflex also keeping the GPU at its highest clocks, which lowers latency when the CPU limits the frame
  /// but uses more power.
  Boost,
}
