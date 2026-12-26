/// Result of one switch sweep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlifeSwitchReport {
  /// Tick of the sweep, or `None` before the first one and while the switch rests.
  pub tick: Option<u64>,
  /// Number of objects checked on the level.
  pub swept: usize,
  /// Number of objects brought online, without the ones they hold. `went_offline` counts the reverse.
  pub went_online: usize,
  pub went_offline: usize,
}

impl AlifeSwitchReport {
  /// Describes the sweep with its tick, in one line.
  pub fn describe(&self) -> String {
    match self.tick {
      Some(tick) => format!(
        "The switch at tick {tick} weighed {} objects, brought {} online and took {} offline",
        self.swept, self.went_online, self.went_offline
      ),
      None => String::from("The switch has not swept: no update yet, or the actor is on no level the graph holds"),
    }
  }
}
