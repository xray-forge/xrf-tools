use std::any::Any;
use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_body::{CreatureBodies, HitBoxSet};
use xrf_game_objects::StateResources;

/// The hitbox sets a running game's bodies already wear, by visual: what a check reading a save back on the loop thread
/// finds them by, as a load reads them through the game's cache.
pub(crate) struct GameBodyResources {
  sets: HashMap<Arc<str>, Arc<HitBoxSet>>,
}

impl GameBodyResources {
  /// The sets `bodies` wear.
  pub(crate) fn of(bodies: &CreatureBodies) -> Self {
    Self {
      sets: bodies
        .get_bodies()
        .iter()
        .map(|(_, body)| (Arc::clone(&body.visual), Arc::clone(&body.hit_boxes)))
        .collect(),
    }
  }
}

impl StateResources for GameBodyResources {
  fn find(&mut self, kind: &'static str, key: &str) -> XrfResult<Arc<dyn Any + Send + Sync>> {
    if kind != HitBoxSet::KIND {
      return Err(XrfError::unsupported(format!("Bodies give no {kind}")));
    }

    self
      .sets
      .get(key)
      .map(|set| Arc::clone(set) as Arc<dyn Any + Send + Sync>)
      .ok_or_else(|| XrfError::not_found(format!("No body wears '{key}'")))
  }
}
