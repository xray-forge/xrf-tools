use std::sync::Arc;

use xrf_game_contract::Hit;

/// Hit that a handler refused, so its target never took it.
#[derive(Clone, Debug, PartialEq)]
pub struct RefusedHit {
  /// Hit as the handlers asked before left it.
  pub hit: Hit,
  /// Name of the handler that refused it.
  pub handler: Arc<str>,
}
