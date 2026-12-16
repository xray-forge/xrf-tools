use std::time::Instant;

use xrf_logging::ProcessStart;

/// One load stage's state: begin and end times and a fraction from 0 to 1 while it runs. The server's progress keeps
/// one per stage of its own, and a run that shows the game one per stage it adds, so every stage is timed and logged
/// alike.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GameLoadStageState {
  began: Option<Instant>,
  ended: Option<Instant>,
  fraction: f32,
}

impl GameLoadStageState {
  /// Creates a stage begun at `began`.
  pub fn begun_at(began: Instant) -> Self {
    Self {
      began: Some(began),
      ..Self::default()
    }
  }

  /// Begins the stage; ignored when repeated.
  pub(crate) fn begin(&mut self) {
    self.began.get_or_insert_with(Instant::now);
  }

  /// Sets the stage to `fraction` from 0 to 1, beginning it if needed.
  pub fn advance(&mut self, fraction: f32) {
    self.begin();
    self.fraction = fraction;
  }

  /// Ends the stage and logs its time under `title`; ignored when repeated.
  pub fn finish(&mut self, title: &str) {
    if self.ended.is_some() {
      return;
    }

    let now: Instant = Instant::now();
    let began: Instant = *self.began.get_or_insert(now);

    self.ended = Some(now);
    log::info!(
      "Loading: {title} took {:.1?}, done {:.1?} after launch",
      now.duration_since(began),
      ProcessStart::get_uptime()
    );
  }

  /// Returns its share of the load: 1 once ended, its fraction while running, 0 before.
  pub fn get_share(&self) -> f32 {
    if self.ended.is_some() {
      1.0
    } else if self.began.is_some() {
      self.fraction.clamp(0.0, 1.0)
    } else {
      0.0
    }
  }

  /// Returns whether it began and has not ended.
  pub fn is_running(&self) -> bool {
    self.began.is_some() && self.ended.is_none()
  }

  /// Returns whether it ended.
  pub fn is_ended(&self) -> bool {
    self.ended.is_some()
  }
}
