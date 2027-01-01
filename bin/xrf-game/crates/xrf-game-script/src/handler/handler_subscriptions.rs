use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_game_serialization::StateSerialize;

/// Handlers that scripts subscribed to one object, by name.
///
/// A save keeps the names, and the functions come from the scripts of the game that loads it.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct HandlerSubscriptions {
  pub handlers: BTreeSet<Arc<str>>,
}
