use xrf_game_movement::MovementCamera;
use xrf_game_objects::TeleportKind;

/// The view's camera as one frame draws it, with the strongest jump since the frame drawn before: a pose, a level
/// entered, a load, or a free camera stood elsewhere or left. `None` when the view moved on, so what smooths across
/// frames may go on; the first frame a level is drawn in is a cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameDrawnCamera {
  pub(crate) camera: MovementCamera,
  pub(crate) teleport: Option<TeleportKind>,
  /// The number of the latest cut the view declared, this frame's where it is one (`WorldHostView::cut`).
  pub(crate) cut: u64,
  /// How far the frame fades to black as a cover over a jump stands (`WorldHostView::fade`).
  pub(crate) fade: f32,
}
