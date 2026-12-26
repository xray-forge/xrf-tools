use serde::Serialize;
use xrf_game_animation::CreatureMotion;

/// Motion of a creature as agents read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectMotionReading<'a> {
  /// `idle`, `walk`, `run` or `death`.
  pub(crate) cycle: &'static str,
  /// Name of the motion of each partition.
  pub(crate) motions: Vec<&'a str>,
  /// Motion played in place of a death motion the visual lacks; null for a cycle by speed.
  pub(crate) fallback: Option<&'static str>,
  /// Tick the cycle began on.
  pub(crate) started_tick: u64,
  /// Playback rate, 1 for the motions' own speed.
  pub(crate) rate: f32,
}

impl<'a> GameInspectMotionReading<'a> {
  pub(crate) fn of(motion: &'a CreatureMotion) -> Self {
    let motions: Vec<(&str, Option<&'static str>)> = motion.get_motions();

    Self {
      cycle: motion.cycle.get_label(),
      fallback: motions.iter().find_map(|(_, fallback)| *fallback),
      motions: motions.into_iter().map(|(name, _)| name).collect(),
      started_tick: motion.started,
      rate: motion.rate,
    }
  }
}
