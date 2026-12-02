use xrf_game_objects::ObjectId;

/// Event about one object, ordered by its id in an `EventBuffer`.
pub trait ObjectEvent {
  /// Returns the object.
  fn get_object(&self) -> ObjectId;
}
