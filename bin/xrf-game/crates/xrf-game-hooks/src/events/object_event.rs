use xrf_game_objects::ObjectId;

/// Event about one object, ordered by its id in an `EventBuffer`.
pub trait ObjectEvent {
  /// Returns the object the event is about.
  fn get_object(&self) -> ObjectId;
}
