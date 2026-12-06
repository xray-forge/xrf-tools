use std::sync::Arc;

use xrf_game_objects::{StateDigest, StateHasher};

use crate::hit_box::hit_box_set::HitBoxSet;

/// An online creature's body: the visual it wears and that visual's hitbox set, shared with every creature wearing it.
/// Two bodies are the same when they wear the same visual's set; only the visual's name is digested, the set following
/// from the game's files.
#[derive(Clone, Debug)]
pub struct CreatureBody {
  pub visual: Arc<str>,
  pub hit_boxes: Arc<HitBoxSet>,
}

impl PartialEq for CreatureBody {
  fn eq(&self, other: &Self) -> bool {
    self.visual == other.visual && Arc::ptr_eq(&self.hit_boxes, &other.hit_boxes)
  }
}

impl StateDigest for CreatureBody {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { visual, hit_boxes: _ } = self;

    visual.as_ref().digest(hasher);
  }
}
