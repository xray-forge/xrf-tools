/// What NVIDIA Reflex was doing when a viewport's frames were last reported.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ReportedReflex {
  /// Whether it paced the frames.
  pub is_pacing: bool,
  /// The driver's game-to-render latency in milliseconds, none while it gives none.
  pub latency: Option<f32>,
}
