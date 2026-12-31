use std::fmt;

use serde::Serialize;
use xrf_game_weapons::WeaponConfig;

/// Shots of one gun that kill, with the time they take.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShotsToKill {
  /// Bullets that have to hit.
  pub hits: u32,
  /// Shots that fire as many bullets.
  pub shots: u32,
  /// Seconds from the first shot to the last, without the reloads.
  pub seconds: f32,
  /// Reloads between the shots, from a full magazine.
  pub reloads: u32,
}

impl ShotsToKill {
  /// Returns the shots by the gun of `config` that land `hits` bullets, with `pellets` in each shot.
  pub(crate) fn of_hits(config: &WeaponConfig, pellets: u32, hits: u32) -> Self {
    let shots: u32 = hits.div_ceil(pellets.max(1));

    Self {
      hits,
      shots,
      seconds: config.get_time_of_shots(shots),
      reloads: config.count_reloads(shots),
    }
  }
}

impl fmt::Display for ShotsToKill {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{} in {:.2}s", self.shots, self.seconds)?;

    if self.reloads > 0 {
      write!(formatter, " +{}r", self.reloads)?;
    }

    Ok(())
  }
}
