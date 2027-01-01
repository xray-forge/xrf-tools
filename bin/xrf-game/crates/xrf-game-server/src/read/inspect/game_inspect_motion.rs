use serde::Serialize;
use xrf_game_animation::CreatureMotion;

/// Motion of an inspected creature.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectMotion {
  /// `idle`, `walk`, `run`, `stagger` or `death`.
  pub(crate) cycle: &'static str,
  /// Name of the motion of each partition.
  pub(crate) motions: Vec<String>,
  /// Motion played in place of a death motion the visual lacks; null for any other cycle.
  pub(crate) fallback: Option<&'static str>,
  /// Tick the cycle began on.
  pub(crate) started_tick: u64,
  /// Playback rate, 1 for the motions' own speed.
  pub(crate) rate: f32,
}

impl GameInspectMotion {
  pub(crate) fn of(motion: &CreatureMotion) -> Self {
    let motions: Vec<(&str, Option<&'static str>)> = motion.get_motions();

    Self {
      cycle: motion.cycle.get_label(),
      fallback: motions.iter().find_map(|(_, fallback)| *fallback),
      motions: motions.into_iter().map(|(name, _)| String::from(name)).collect(),
      started_tick: motion.started,
      rate: motion.rate,
    }
  }

  /// Describes the cycle and its rate, or the death motion, and the tick it began on.
  pub(crate) fn describe(&self) -> String {
    let Self {
      cycle,
      rate,
      started_tick,
      ..
    } = self;

    if self.fallback.is_some() {
      format!("{cycle} {} since tick {started_tick}", self.motions.join(", "))
    } else {
      format!("{cycle} ×{rate:.2} since tick {started_tick}")
    }
  }
}
