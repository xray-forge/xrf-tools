use serde::{Deserialize, Serialize};
use xrf_renderer_core::RenderGpu;
use xrf_setting_schema::SettingSchema;

use crate::settings::gpu::render_backend::RenderBackend;
use crate::settings::render_frame_rate::RenderFrameRate;
use crate::settings::render_graph_settings::RenderGraphSettings;
use crate::settings::render_low_latency::RenderLowLatency;
use crate::settings::render_streaming_pools::RenderStreamingPools;
use crate::settings::render_thread_affinity::RenderThreadAffinity;
use crate::view::render_texture_filtering::RenderTextureFiltering;
use crate::view::render_texture_quality::RenderTextureQuality;

/// Default GPU time a frame gives to deferrable work, in milliseconds.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_DEFAULT_TIME_SLICE_BUDGET: f32 = 0.5;

/// Most GPU time a frame gives to deferrable work, in milliseconds, whether from its spare time or from the settings.
pub const RENDER_TIME_SLICE_MOST: f32 = 4.0;

/// Settings shared by every viewport of the renderer.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderSettings {
  pub frame_rate: RenderFrameRate,
  /// Low latency mode for the frames of a low-latency window; the frame rate limit applies in every mode.
  pub low_latency: RenderLowLatency,
  /// Whether each pass is timed on the GPU, on devices that support timestamps.
  pub is_gpu_timed: bool,
  /// Cores that the render thread and its recording pool may run on.
  pub thread_affinity: RenderThreadAffinity,
  /// Optimizations of the frame graph.
  pub graph: RenderGraphSettings,
  /// Graphics API to draw with.
  ///
  /// One that cannot start falls back to the first that does. The `XRF_RENDER_BACKEND` environment variable overrides
  /// the setting.
  #[setting(none = "the first that starts")]
  pub backend: Option<RenderBackend>,
  /// GPU to draw with, one of the adapters the host lists.
  ///
  /// One that the backend does not have falls back to the backend's high-performance adapter.
  #[setting(supplied = RenderGpu::LIST, none = "the one the backend picks")]
  pub gpu: Option<RenderGpu>,
  /// Least GPU time each frame gives to work that can wait, in milliseconds.
  ///
  /// That work is drawn once in several frames, such as shadow cascades, top-down maps, the reflection probe and the
  /// sky's refill. A frame held to a limit or to vsync also gives its spare time, up to the most this setting allows.
  #[setting(min = 0, max = RENDER_TIME_SLICE_MOST)]
  pub time_slice_budget: f32,
  /// Texture filtering of the level's surfaces in every viewport; object pictures have their own.
  pub texture_filtering: RenderTextureFiltering,
  /// Largest size the textures are loaded at, in place of X-Ray's `texture_lod`; object pictures have their own.
  ///
  /// A texture covering a whole level, such as a lightmap, or packing many pictures, such as sprites, is kept whole.
  pub texture_quality: RenderTextureQuality,
  /// Whether the levels' textures keep only the mips their views need in GPU memory, rather than every mip.
  ///
  /// The mips a view needs are loaded before it comes near enough to show them, so the picture stays the same.
  pub is_texture_streaming: bool,
  /// GPU memory for the levels' textures and geometry.
  pub streaming_pools: RenderStreamingPools,
}

impl Default for RenderSettings {
  fn default() -> Self {
    Self {
      frame_rate: RenderFrameRate::default(),
      low_latency: RenderLowLatency::default(),
      is_gpu_timed: false,
      thread_affinity: RenderThreadAffinity::default(),
      graph: RenderGraphSettings::default(),
      backend: None,
      gpu: None,
      time_slice_budget: RENDER_DEFAULT_TIME_SLICE_BUDGET,
      texture_filtering: RenderTextureFiltering::default(),
      texture_quality: RenderTextureQuality::default(),
      is_texture_streaming: true,
      streaming_pools: RenderStreamingPools::default(),
    }
  }
}

impl RenderSettings {
  /// Serialized names of the shared settings a preset chooses; it leaves the rest, which depend on the device.
  #[cfg(any(test, feature = "typescript-bindings"))]
  pub(crate) const PRESET_SETTINGS: [&'static str; 2] = ["textureFiltering", "textureQuality"];

  /// Clamps every setting to its schema bounds, as the renderer does on receipt, so a host shows the value in use.
  pub fn hold_to_bounds(&mut self) {
    SettingSchema::hold_to_bounds(self);
  }

  /// Returns the schema of the settings a preset chooses (`PRESET_SETTINGS`).
  #[cfg(any(test, feature = "typescript-bindings"))]
  pub(crate) fn describe_preset() -> xrf_collections::BTreeMap<String, xrf_setting_schema::SettingNode> {
    let xrf_setting_schema::SettingNode::Group(mut settings) = Self::describe() else {
      unreachable!("a struct describes a group");
    };

    settings.retain(|key, _| Self::PRESET_SETTINGS.contains(&key.as_str()));

    settings
  }
}
