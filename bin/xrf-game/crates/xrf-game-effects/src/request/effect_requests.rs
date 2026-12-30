use xrf_game_serialization::StateSerialize;

use crate::request::effect_request::EffectRequest;

/// Requests for the effects on one creature, a row of the world, in the order made. A creature without requests has no
/// row.
#[derive(Clone, Debug, Default, Eq, PartialEq, StateSerialize)]
pub struct EffectRequests {
  pub requests: Vec<EffectRequest>,
}
