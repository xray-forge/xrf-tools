use std::sync::Arc;

use xrf_game_contract::Hit;

/// Hit that a handler refused, so its target never took it.
#[derive(Clone, Debug, PartialEq)]
pub struct RefusedHit {
  /// Hit as the handlers asked before left it.
  pub hit: Hit,
  /// Handler that refused it, as the log names it.
  pub handler: Arc<str>,
}
