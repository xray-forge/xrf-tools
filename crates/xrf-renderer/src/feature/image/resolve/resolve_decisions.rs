/// Resolve values of a view's frame, decided before other units prepare, so that they read this frame's.
#[derive(Clone, Copy, Default)]
pub(crate) struct ResolveDecisions {
  /// Number of frames gathered by the temporal resolve, or the reference's sample, which rotates screen-space noise.
  pub noise_frame: u32,
  /// Sample of the reference the frame is drawn as; `None` outside a reference.
  pub reference_sample: Option<u32>,
  /// Whether a temporal resolve gathers the frame with the ones before it, which averages out noise that turns by
  /// `noise_frame`.
  pub is_temporal: bool,
  /// Whether DLSS ray reconstruction resolves the frame, which decides how traced and raw signals are prepared.
  pub is_ray_reconstructed: bool,
}
