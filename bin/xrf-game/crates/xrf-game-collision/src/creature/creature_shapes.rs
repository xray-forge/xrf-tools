use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::creature::creature_shape::CreatureShape;

/// The form each creature stands in for others to collide with, by the section objects made of it name.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct CreatureShapes {
  shapes: BTreeMap<String, Arc<CreatureShape>>,
}

impl CreatureShapes {
  /// A table of `shapes` by section.
  pub fn new(shapes: impl IntoIterator<Item = (String, Arc<CreatureShape>)>) -> Self {
    Self {
      shapes: shapes.into_iter().collect(),
    }
  }

  /// Returns the form a creature of `section` stands in; `None` for one of no body.
  pub fn find(&self, section: &str) -> Option<&CreatureShape> {
    self.shapes.get(section).map(Arc::as_ref)
  }

  pub fn len(&self) -> usize {
    self.shapes.len()
  }

  pub fn is_empty(&self) -> bool {
    self.shapes.is_empty()
  }
}
