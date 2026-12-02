/// Full-window loading view shown while the level streams in, hiding it being built around the camera: what loads,
/// progress and a detail line. A stand-in until the game has its own interface.
#[derive(Clone, Debug, PartialEq)]
pub struct DeveloperLoading {
  pub title: String,
  /// Progress from 0 to 1.
  pub progress: f32,
  pub detail: String,
}
