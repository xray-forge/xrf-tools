/// What one sweep of the switch did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlifeSwitchReport {
  /// The tick it swept at, none before the first sweep or while the switch rests.
  pub tick: Option<u64>,
  /// Objects of the level it weighed.
  pub swept: usize,
  /// Objects it brought online, and took offline, children aside.
  pub went_online: usize,
  pub went_offline: usize,
}

impl AlifeSwitchReport {
  /// The sweep as a line, with the tick it ran at.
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
