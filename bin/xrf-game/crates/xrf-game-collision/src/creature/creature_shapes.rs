use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::EntityName;

use crate::creature::creature_shape::CreatureShape;

/// Form each creature collides in, by its entity.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct CreatureShapes {
  shapes: BTreeMap<EntityName, Arc<CreatureShape>>,
}

impl CreatureShapes {
  /// Creates a table of `shapes` by entity.
  pub fn new(shapes: impl IntoIterator<Item = (EntityName, Arc<CreatureShape>)>) -> Self {
    Self {
      shapes: shapes.into_iter().collect(),
    }
  }

  /// Returns the form of a creature of `entity`, or `None` for one without a body.
  pub fn find(&self, entity: &EntityName) -> Option<&CreatureShape> {
    self.shapes.get(entity).map(Arc::as_ref)
  }

  pub fn len(&self) -> usize {
    self.shapes.len()
  }

  pub fn is_empty(&self) -> bool {
    self.shapes.is_empty()
  }
}
