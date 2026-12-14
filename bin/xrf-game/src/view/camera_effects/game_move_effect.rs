use xrf_game_contract::MovementAction;
use xrf_game_movement::WalkPace;
use xrf_game_state::GameFrame;

/// Camera animation played as the walking actor starts a move (`g_cl_CheckControls`), from
/// `anims\camera_effects\actor_move`, in the order X-Ray picks one when several start at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum GameMoveEffect {
  Sprint,
  StrafeLeft,
  StrafeRight,
  Forward,
  Back,
}

impl GameMoveEffect {
  /// Every move effect, in X-Ray's order.
  pub(crate) const ALL: [Self; 5] = [
    Self::Sprint,
    Self::StrafeLeft,
    Self::StrafeRight,
    Self::Forward,
    Self::Back,
  ];

  /// Directory of the move animations under the game's animations.
  pub(crate) const DIRECTORY: &'static str = "anims\\camera_effects\\actor_move";

  /// Returns the animation's file name in [`Self::DIRECTORY`].
  pub(crate) fn get_file_name(self) -> &'static str {
    match self {
      Self::Sprint => "sprint.anm",
      Self::StrafeLeft => "strafe_left.anm",
      Self::StrafeRight => "strafe_right.anm",
      Self::Forward => "move_fwd.anm",
      Self::Back => "move_back.anm",
    }
  }

  /// Returns the moves `frame`'s actor makes, in X-Ray's order: sprinting, and each way its keys push it, opposite keys
  /// cancelling out (`mstate_real`).
  pub(crate) fn of_frame(frame: &GameFrame) -> Vec<Self> {
    let ahead: f32 = frame.held.get_axis(MovementAction::Forward, MovementAction::Back);
    let sideways: f32 = frame.held.get_axis(MovementAction::Right, MovementAction::Left);

    Self::ALL
      .into_iter()
      .filter(|effect| match effect {
        Self::Sprint => frame.gait == Some(WalkPace::Sprint),
        Self::StrafeLeft => sideways < 0.0,
        Self::StrafeRight => sideways > 0.0,
        Self::Forward => ahead > 0.0,
        Self::Back => ahead < 0.0,
      })
      .collect()
  }
}
