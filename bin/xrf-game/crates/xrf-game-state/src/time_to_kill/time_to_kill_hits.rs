/// Bullets that kill by hits on one zone of a body, whose bones may be protected differently.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TimeToKillHits {
  /// Hits on the bone that takes the fewest; `None` where no hit on the zone harms.
  pub(crate) fewest: Option<u32>,
  /// Hits on the bone that takes the most; `None` where hits on some bone never harm.
  pub(crate) most: Option<u32>,
}

impl TimeToKillHits {
  /// Returns the ends of `hits`, the hits on each bone of a zone, with `None` where they never harm.
  pub(crate) fn of_bones(hits: &[Option<u32>]) -> Self {
    let harming = || hits.iter().flatten().copied();

    Self {
      fewest: harming().min(),
      most: harming().max().filter(|_| hits.iter().all(Option::is_some)),
    }
  }
}
