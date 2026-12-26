/// Full-window loading view with a title, progress and a detail line, hiding the level while it streams in.
#[derive(Clone, Debug, PartialEq)]
pub struct OverlayLoading {
  pub title: String,
  /// Progress from 0 to 1.
  pub progress: f32,
  pub detail: String,
}
