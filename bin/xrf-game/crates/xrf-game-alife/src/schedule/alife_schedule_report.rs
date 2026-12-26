/// Result of one schedule update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlifeScheduleReport {
  /// Tick of the update, or `None` before the first.
  pub tick: Option<u64>,
  /// Number of offline objects updated.
  pub updated: usize,
}

impl AlifeScheduleReport {
  /// Describes the update with its tick, in one line.
  pub fn describe(&self) -> String {
    match self.tick {
      Some(tick) => format!("The schedule at tick {tick} updated {} offline", self.updated),
      None => String::from("The schedule has not updated yet"),
    }
  }
}
