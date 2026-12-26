use xrf_game_objects::ObjectId;

/// Object the player's look may land on. Its distance ranks it: along the view ray for what the crosshair meets, or off
/// that ray for an item.
pub(crate) struct GameLookCandidate {
  pub(crate) object: ObjectId,
  pub(crate) distance: f32,
}

impl GameLookCandidate {
  /// Returns the nearest of `candidates`; the first one wins a tie.
  pub(crate) fn find_nearest(candidates: impl Iterator<Item = Self>) -> Option<ObjectId> {
    candidates
      .min_by(|left, right| left.distance.total_cmp(&right.distance))
      .map(|candidate| candidate.object)
  }
}
