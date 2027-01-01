use xrf_game_contract::Hit;

use crate::event::refused_hit::RefusedHit;

/// Hits of a tick once the before-hit handlers answered, each list in the order the hits came.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnsweredHits {
  /// Hits that creatures take, as the handlers left them.
  pub kept: Vec<Hit>,
  pub refused: Vec<RefusedHit>,
}
