use xrf_renderer_contract::{
  RenderAntialiasing, RenderAppliedReport, RenderDrawableReport, RenderLightsReport, RenderMeterReading,
  RenderParticlesReport, RenderStaticReport,
};

/// Reports of a view's recent frames, taken together each report round.
#[derive(Default)]
pub(crate) struct ViewReports {
  /// Static draws' pools, and the kept and hidden counts of the latest counted cull.
  pub static_draws: RenderStaticReport,
  pub lights: RenderLightsReport,
  /// Scene's particle simulation since the last report, and the quads this view drew.
  pub particles: RenderParticlesReport,
  /// Counts of each drawable kind besides the static scene, read back like the static draws'.
  pub drawables: Vec<RenderDrawableReport>,
  /// Last reading of the spot meter; `None` while the view does not meter.
  pub meter: Option<RenderMeterReading>,
  /// Size the scene is drawn at; `None` before the targets exist.
  pub render_size: Option<(u32, u32)>,
  /// Size the frame is resolved at; `None` before the targets exist.
  pub output_size: Option<(u32, u32)>,
  /// Temporal resolve in use, otherwise the antialiasing, or none.
  pub antialiasing: RenderAntialiasing,
  /// Whether DLSS ray reconstruction resolves the frame.
  pub is_ray_reconstructed: bool,
  /// Settings the frames are drawn with, resolved from the requested options; the viewport adds the weather's light.
  pub applied: RenderAppliedReport,
}
