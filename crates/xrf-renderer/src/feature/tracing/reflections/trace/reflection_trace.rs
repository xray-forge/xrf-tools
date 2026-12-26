use xrf_renderer_contract::{RenderTraceSize, RenderViewOptions};

/// Settings of a frame's screen-space reflection trace. Without one, every pass is skipped and the histories are
/// dropped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ReflectionTrace {
  /// Traced size from the settings. A raw trace is always full size.
  pub trace_size: RenderTraceSize,
  /// Scale of the share of a surface's reflection that a traced one replaces, and of a puddle coat's reflectance.
  pub intensity: f32,
  /// Scale of the light of the sky's highlights.
  pub sky_gain: f32,
  /// Whether DLSS ray reconstruction takes the trace raw: every pixel traces every frame, and the denoiser does not
  /// run.
  pub is_raw: bool,
}

impl ReflectionTrace {
  pub(crate) const TRACE_PASS: &'static str = "reflection trace";
  pub(crate) const SCENE_PASS: &'static str = "reflection scene";
  pub(crate) const REPROJECT_PASS: &'static str = "reflection reproject";
  pub(crate) const AVERAGE_PASS: &'static str = "reflection average";
  pub(crate) const PREFILTER_PASS: &'static str = "reflection prefilter";
  pub(crate) const RESOLVE_PASS: &'static str = "reflection resolve";
  pub(crate) const UPSCALE_PASS: &'static str = "reflection upscale";
  pub(crate) const GUIDE_PASS: &'static str = "reflection guide";
  pub(crate) const TILE_MASK_PASS: &'static str = "reflection tile mask";
  pub(crate) const AVERAGE_TILE_MASK_PASS: &'static str = "reflection average tile mask";
  pub(crate) const FRAME_TILE_MASK_PASS: &'static str = "reflection frame tile mask";

  /// Returns the trace of a view, `None` when it is unlit, a wireframe or uses the engine's own reflections.
  pub(crate) fn new(options: &RenderViewOptions) -> Option<Self> {
    let settings = &options.features.reflections;

    if !options.mode.is_lit || options.mode.is_wireframe || !settings.is_drawn() {
      return None;
    }

    Some(Self {
      trace_size: settings.trace_size,
      intensity: settings.intensity,
      sky_gain: settings.sky_gain,
      is_raw: false,
    })
  }

  /// Returns the same trace, raw when DLSS ray reconstruction resolves the frame (`is_reconstructed`).
  pub(crate) fn with_raw(self, is_reconstructed: bool) -> Self {
    Self {
      is_raw: is_reconstructed,
      ..self
    }
  }

  /// Returns the frame pixels per traced pixel, each way; one for a raw trace.
  pub(crate) fn get_ratio(self) -> u32 {
    if self.is_raw { 1 } else { self.trace_size.get_ratio() }
  }
}
