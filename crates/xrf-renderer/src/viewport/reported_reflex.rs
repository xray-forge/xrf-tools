/// State of NVIDIA Reflex when a viewport's frames were last recorded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ReportedReflex {
  /// Whether it paced the frames.
  pub is_pacing: bool,
  /// Driver's game-to-render latency in milliseconds; `None` while it reports none.
  pub latency: Option<f32>,
}
