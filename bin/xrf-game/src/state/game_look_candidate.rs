use xrf_game_objects::ObjectId;

/// An object the player's look may land on, with what ranks it, nearest first: how far along the view ray the
/// crosshair meets it, or how far an item lies off that ray.
pub(crate) struct GameLookCandidate {
  pub(crate) object: ObjectId,
  pub(crate) distance: f32,
}

impl GameLookCandidate {
  /// Returns the nearest of `candidates`, the first of equals, so the order the objects came in breaks ties.
  pub(crate) fn find_nearest(candidates: impl Iterator<Item = Self>) -> Option<ObjectId> {
    candidates
      .min_by(|left, right| left.distance.total_cmp(&right.distance))
      .map(|candidate| candidate.object)
  }
}
