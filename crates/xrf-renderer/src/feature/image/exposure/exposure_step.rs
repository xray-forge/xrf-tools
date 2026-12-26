/// Step of one frame's exposure adaptation.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ExposureStep {
  /// Seconds since the last measured frame.
  pub delta: f32,
  /// Share by which the engine's adaptation moves at the authored and anchored levels.
  pub engine_blend: f32,
  /// Whether the scale goes straight to its target, as on the first measured frame.
  pub is_snapped: bool,
  /// Whether a lightning strike lights the frame or did a moment ago; the physical levels then hold their scale, so the
  /// flash does not read as a lasting change of light.
  ///
  /// The authored and anchored levels keep adapting, as the engine does.
  pub is_held: bool,
}
