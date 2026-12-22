use xrf_game_server::{GameCreaturePath, GameCreaturePathState};

use crate::draw::game_draw_colors::GameDrawColors;

/// What a creature's way is coloured by, the worst news first.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum GameDrawnPathColor {
  /// It does not get on, or no way leads there.
  Blocked,
  /// It makes way for another.
  GivingWay,
  /// It is on its way or there.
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
