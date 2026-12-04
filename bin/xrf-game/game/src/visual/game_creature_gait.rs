use crate::visual::game_creature_kind::GameCreatureKind;

/// How a creature that walks is animated: its kind, and the speeds its section walks and runs at in metres a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameCreatureGait {
  pub kind: GameCreatureKind,
  pub walk_speed: f32,
  pub run_speed: f32,
}
