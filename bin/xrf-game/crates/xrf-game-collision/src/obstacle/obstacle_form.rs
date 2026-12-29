use std::sync::Arc;

use xrf_game_objects::EntityName;

/// Form of an obstacle, named by its source so that a change is noticed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ObstacleForm {
  /// Static prop in the shell of its visual.
  Prop { visual: Arc<str> },
  /// Living creature in the form of its entity.
  Creature { entity: EntityName },
}
