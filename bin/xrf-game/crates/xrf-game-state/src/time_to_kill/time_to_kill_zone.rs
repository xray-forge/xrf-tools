use std::fmt;

use serde::Serialize;

use crate::time_to_kill::shots_to_kill::ShotsToKill;

/// Shots that kill by hits on one zone of a body. Its bones may be protected differently, so there are two ends.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeToKillZone {
  /// Name of the zone; `None` for hits on no bone, in a game that defines no zones.
  pub zone: Option<String>,
  /// Shots on the bone that takes the fewest; `None` where no shot on the zone harms.
  pub fewest: Option<ShotsToKill>,
  /// Shots on the bone that takes the most; `None` where shots on some bone never harm.
  pub most: Option<ShotsToKill>,
}

impl TimeToKillZone {
  /// Returns the ends of `shots`, the shots on each bone of `zone`, with `None` where they never harm.
  pub(crate) fn of_shots(zone: Option<&str>, shots: &[Option<ShotsToKill>]) -> Self {
    let harming = || shots.iter().flatten().copied();

    Self {
      zone: zone.map(String::from),
      fewest: harming().min_by_key(|shots| shots.hits),
      most: harming()
        .max_by_key(|shots| shots.hits)
        .filter(|_| shots.iter().all(Option::is_some)),
    }
  }
}

impl fmt::Display for TimeToKillZone {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match (&self.fewest, &self.most) {
      (None, _) => formatter.write_str("never"),
      (Some(fewest), None) => write!(formatter, "{fewest} - never"),
      (Some(fewest), Some(most)) if fewest == most => fewest.fmt(formatter),
      (Some(fewest), Some(most)) => write!(formatter, "{fewest} - {most}"),
    }
  }
}
