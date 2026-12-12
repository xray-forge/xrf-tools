use std::sync::Arc;

/// What an object stands as for the player to collide with, by what its form is read from, so a change of it is seen.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ObstacleForm {
  /// A prop, still in its visual's shell.
  Prop { visual: Arc<str> },
  /// A living creature, in its section's character form wherever it stands.
  Creature { section: String },
}
