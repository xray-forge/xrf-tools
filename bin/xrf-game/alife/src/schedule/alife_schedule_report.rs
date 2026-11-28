/// What one update of the schedule did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlifeScheduleReport {
  /// The tick it updated at, none before the first update.
  pub tick: Option<u64>,
  /// Offline objects it updated.
  pub updated: usize,
}

impl AlifeScheduleReport {
  /// The update as a line, with the tick it ran at.
  pub fn describe(&self) -> String {
    match self.tick {
      Some(tick) => format!("The schedule at tick {tick} updated {} offline", self.updated),
      None => String::from("The schedule has not updated yet"),
    }
  }
}
