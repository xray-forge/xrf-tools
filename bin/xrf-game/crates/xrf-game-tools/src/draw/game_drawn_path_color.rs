use xrf_game_server::{GameCreaturePath, GameCreaturePathState};

use crate::draw::game_draw_colors::GameDrawColors;

/// Progress of a creature that colours its path, worst first.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum GameDrawnPathColor {
  /// Blocked, or no way leads to the goal.
  Blocked,
  /// Giving way to another creature.
  GivingWay,
  /// On its way, held, searching or arrived.
  Walking,
}

impl GameDrawnPathColor {
  pub(crate) fn of(path: &GameCreaturePath) -> Self {
    match path.state {
      GameCreaturePathState::Blocked | GameCreaturePathState::Failed => Self::Blocked,
      _ if path.gives_way_to.is_some() => Self::GivingWay,
      GameCreaturePathState::Walking
      | GameCreaturePathState::Held
      | GameCreaturePathState::Searching
      | GameCreaturePathState::Arrived => Self::Walking,
    }
  }

  pub(crate) fn get_color(self) -> [f32; 3] {
    match self {
      Self::Blocked => GameDrawColors::PATH_BLOCKED,
      Self::GivingWay => GameDrawColors::PATH_GIVING_WAY,
      Self::Walking => GameDrawColors::PATH,
    }
  }
}
