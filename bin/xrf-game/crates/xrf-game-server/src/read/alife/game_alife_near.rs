use std::cmp::Ordering;

use xrf_game_objects::ObjectId;

/// Object or squad with its squared distance from the player, a candidate for the nearest lists.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameAlifeNear {
  pub(crate) id: ObjectId,
  pub(crate) squared: f32,
}

impl GameAlifeNear {
  /// Keeps the `rows` nearest of `weighed`, nearest first, with ties by id.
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

  /// Orders by distance, then id.
  fn compare(&self, other: &Self) -> Ordering {
    self
      .squared
      .total_cmp(&other.squared)
      .then_with(|| self.id.cmp(&other.id))
  }
}
