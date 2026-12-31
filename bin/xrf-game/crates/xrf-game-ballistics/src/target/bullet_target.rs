use xrf_game_objects::ObjectId;

/// Body part that a bullet or a strike hits: an object and a bone of its skeleton.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BulletTarget {
  pub object: ObjectId,
  /// Index of the bone in the object's skeleton.
  pub bone: u16,
}
