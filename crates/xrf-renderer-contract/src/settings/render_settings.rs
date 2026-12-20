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

/// GPU milliseconds a frame gives the work drawn once in so many frames that may wait, unless the settings say
/// otherwise.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_DEFAULT_TIME_SLICE_BUDGET: f32 = 0.5;

/// GPU milliseconds a frame gives the work that may wait at most, so none takes a burst of it at once: what the frame's
/// headroom grants is held under it, and so is the settings' floor.
pub const RENDER_TIME_SLICE_MOST: f32 = 4.0;

/// The coarsest `texture_lod` there is, the engine's own bound.
pub const RENDER_TEXTURE_LOD_MOST: u32 = 4;

/// What every viewport of the renderer draws with.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderSettings {
  pub frame_rate: RenderFrameRate,
  /// NVIDIA Reflex Low Latency for a low-latency window's frames, which the frame rate's limit holds either way.
  pub low_latency: RenderLowLatency,
  /// Whether each pass of a frame is timed on the GPU, where the device writes timestamps.
  pub is_gpu_timed: bool,
  /// Where the render thread and the pool its encode groups record on may run.
  pub thread_affinity: RenderThreadAffinity,
  /// Which of the frame graph's mechanisms the frames compile with.
  pub graph: RenderGraphSettings,
  /// The graphics API to draw with, none for the first that starts; one that cannot start falls back to the first that
  /// does, and `XRF_RENDER_BACKEND` overrides it.
  #[setting(none = "the first that starts")]
  pub backend: Option<RenderBackend>,
  /// The GPU to draw on, one of the machine's adapters its host lists (`RenderGpu::LIST`), none for the one the backend
  /// picks automatically (its high-performance adapter); one the backend does not have falls back to automatic.
  #[setting(supplied = RenderGpu::LIST, none = "the one the backend picks")]
  pub gpu: Option<RenderGpu>,
  /// Milliseconds of GPU time each frame gives at least the work drawn once in so many frames that may wait: the
  /// shadows' cascades and faces, the top-down maps, the reflection probe's faces, the sky's refill. A frame held to a
  /// cap or the display's refresh gives it what headroom it leaves, up to `RENDER_TIME_SLICE_MOST`.
  #[setting(min = 0, max = RENDER_TIME_SLICE_MOST)]
  pub time_slice_budget: f32,
  /// How the level's surfaces sample their textures, which every viewport shares but one showing an object's picture
  /// (`RenderObjectCapture::texture_filtering`).
  pub texture_filtering: RenderTextureFiltering,
  /// `texture_lod`, nought to four: how much coarser than stored the textures load, the engine's texture quality,
  /// which every viewport shares but for a source saying its own (`RenderAssetSource::get_texture_lod`).
  #[setting(min = 0, max = RENDER_TEXTURE_LOD_MOST)]
  pub texture_lod: u32,
  /// How much GPU memory the levels' textures and geometry may hold, what no level uses any more kept within it.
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
      texture_lod: 0,
      streaming_pools: RenderStreamingPools::default(),
    }
  }
}

impl RenderSettings {
  /// The settings a preset chooses, by serialized name: the textures' filtering and quality every viewport shares. The
  /// rest are the device's, which no preset sets.
  #[cfg(any(test, feature = "typescript-bindings"))]
  pub(crate) const PRESET_SETTINGS: [&'static str; 2] = ["textureFiltering", "textureLod"];

  /// Clamps every setting to its schema bounds, as the renderer does on receipt, so hosts show the drawn value.
  pub fn hold_to_bounds(&mut self) {
    SettingSchema::hold_to_bounds(self);
  }

  /// Describes the settings a preset chooses (`PRESET_SETTINGS`) alone, as a tool's feature settings hold them.
  #[cfg(any(test, feature = "typescript-bindings"))]
  pub(crate) fn describe_preset() -> std::collections::BTreeMap<String, xrf_setting_schema::SettingNode> {
    let xrf_setting_schema::SettingNode::Group(mut settings) = Self::describe() else {
      unreachable!("a struct describes a group");
    };

    settings.retain(|key, _| Self::PRESET_SETTINGS.contains(&key.as_str()));

    settings
  }
}
