/// Result of one switch sweep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlifeSwitchReport {
  /// Sweep tick; `None` before the first sweep or while the switch rests.
  pub tick: Option<u64>,
  /// Level objects weighed.
  pub swept: usize,
  /// Objects brought online, excluding children; `went_offline` counts the reverse.
  pub went_online: usize,
  pub went_offline: usize,
}

impl AlifeSwitchReport {
  /// Describes the sweep as a line with its tick.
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
