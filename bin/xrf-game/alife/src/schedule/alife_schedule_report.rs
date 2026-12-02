/// Result of one schedule update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlifeScheduleReport {
  /// Update tick; `None` before the first.
  pub tick: Option<u64>,
  /// Offline objects it updated.
  pub updated: usize,
}

impl AlifeScheduleReport {
  /// Describes the update as a line with its tick.
  pub fn describe(&self) -> String {
    match self.tick {
      Some(tick) => format!("The schedule at tick {tick} updated {} offline", self.updated),
      None => String::from("The schedule has not updated yet"),
    }
  }
}
