use std::any::Any;
use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_body::{BodyModel, CreatureBodies};
use xrf_game_serialization::StateResources;

/// Body models of a running game's bodies, by visual, for a save read back on the loop thread.
pub(crate) struct GameBodyResources {
  sets: HashMap<Arc<str>, Arc<BodyModel>>,
}

impl GameBodyResources {
  /// Collects the models of `bodies`.
  pub(crate) fn of(bodies: &CreatureBodies) -> Self {
    Self {
      sets: bodies
        .get_bodies()
        .iter()
        .map(|(_, body)| (Arc::clone(&body.visual), Arc::clone(&body.model)))
        .collect(),
    }
  }
}

impl StateResources for GameBodyResources {
  fn find(&mut self, kind: &'static str, key: &str) -> XrfResult<Arc<dyn Any + Send + Sync>> {
    if kind != BodyModel::KIND {
      return Err(XrfError::unsupported(format!("Bodies give no {kind}")));
    }

    self
      .sets
      .get(key)
      .map(|set| Arc::clone(set) as Arc<dyn Any + Send + Sync>)
      .ok_or_else(|| XrfError::not_found(format!("No body wears '{key}'")))
  }
}
