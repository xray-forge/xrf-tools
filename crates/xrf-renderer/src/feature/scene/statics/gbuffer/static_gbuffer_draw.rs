use crate::feature::scene::statics::gbuffer::static_gbuffer_part::StaticGBufferPart;

/// Options of one G-buffer draw of the static scene.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StaticGBufferDraw {
  /// Whether the frame is drawn for an inspection view, through its own pipelines.
  pub is_inspected: bool,
  /// Whether the opaque surfaces' depth is drawn before their shading.
  pub is_prepassed: bool,
  /// Part of the draw this pass records.
  pub part: StaticGBufferPart,
}
