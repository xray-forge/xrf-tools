use xrf_game_objects::ObjectId;

/// The body part a bullet meets: the object and the bone of its skeleton whose shape the bullet crossed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BulletTarget {
  pub object: ObjectId,
  /// The bone's index in the object's skeleton.
  pub bone: u16,
}
