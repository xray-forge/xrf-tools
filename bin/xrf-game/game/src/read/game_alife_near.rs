use std::cmp::Ordering;

use xrf_game_objects::ObjectId;

/// An object or squad the A-Life read weighs for its lists: its id and its squared distance from the player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameAlifeNear {
  pub id: ObjectId,
  pub squared: f32,
}

impl GameAlifeNear {
  /// The `rows` nearest of `weighed`, the nearest first, ties by id so the order is the same every read: picked before
  /// they are sorted, so a read over many online objects sorts only the rows it keeps.
  pub(crate) fn keep_nearest(mut weighed: Vec<Self>, rows: usize) -> Vec<Self> {
    if rows == 0 {
      return Vec::new();
    }

    if weighed.len() > rows {
      weighed.select_nth_unstable_by(rows - 1, Self::compare);
      weighed.truncate(rows);
    }

    weighed.sort_unstable_by(Self::compare);
    weighed
  }

  /// The nearer first, then the lower id.
  fn compare(&self, other: &Self) -> Ordering {
    self
      .squared
      .total_cmp(&other.squared)
      .then_with(|| self.id.cmp(&other.id))
  }
}
