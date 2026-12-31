use xrf_game_movement::MovementCamera;
use xrf_game_objects::TeleportKind;

/// View's camera for one drawn frame, with its strongest jump since the previous one, or `None` for continuous
/// movement.
///
/// Smoothing across frames may continue only without a jump. The first frame of a level is a cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameDrawnCamera {
  pub(crate) camera: MovementCamera,
  pub(crate) teleport: Option<TeleportKind>,
  /// Number of the latest cut the view declared, by this frame or an earlier one (`WorldHostView::cut`).
  pub(crate) cut: u64,
  /// Share the frame fades to black, from 0 to 1 (`WorldHostView::fade`).
  pub(crate) fade: f32,
  /// Factor by which it shows things larger than the player's lens alone.
  pub(crate) magnification: f32,
}
