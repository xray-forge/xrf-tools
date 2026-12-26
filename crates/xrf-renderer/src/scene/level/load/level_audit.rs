use std::time::Duration;

use crate::scene::level::load::level_load_blocker::LevelLoadBlocker;

/// Logs what blocks a level outside its normal load.
///
/// It warns once about what still blocks a level that timed out opening, and once for each kind of blocker that appears
/// in the seconds after the level was first ready.
#[derive(Debug, Default)]
pub(crate) struct LevelAudit {
  /// Blockers seen since the level was ready, one of each kind.
  late: Vec<LevelLoadBlocker>,
  is_done: bool,
  /// Whether the opening timeout was already reported.
  has_warned_timeout: bool,
}

impl LevelAudit {
  /// Time after a level is first ready in which a blocker counts as a late arrival of its load.
  pub(crate) const SPAN: Duration = Duration::from_secs(5);

  /// Returns whether the audit still needs this frame's blockers, `since_ready` after the level was first ready.
  pub(crate) fn is_auditing(&self, since_ready: Duration) -> bool {
    !self.is_done && since_ready < Self::SPAN
  }

  /// Returns whether the opening timeout was already reported.
  pub(crate) fn has_warned_timeout(&self) -> bool {
    self.has_warned_timeout
  }

  /// Logs once what still blocks a level that timed out opening `after` its scene was made. The level then streams at
  /// the pace of play and is drawn as it is.
  pub(crate) fn warn_timed_out(&mut self, after: Duration, blockers: &[LevelLoadBlocker]) {
    if self.has_warned_timeout {
      return;
    }

    self.has_warned_timeout = true;

    let blockers: Vec<String> = blockers.iter().map(LevelLoadBlocker::to_string).collect();

    log::warn!(
      "Level stopped opening {after:.1?} after its scene was made, before it is whole: {}",
      blockers.join(", ")
    );
  }

  /// Logs each new kind of blocker, `since_ready` after the level was first ready, and once `SPAN` has passed, whether
  /// anything arrived late.
  pub(crate) fn audit(&mut self, since_ready: Duration, blockers: Vec<LevelLoadBlocker>) {
    if self.is_done {
      return;
    }

    if since_ready >= Self::SPAN {
      self.is_done = true;

      if self.late.is_empty() {
        log::info!("Level blocked by nothing in the {:.1?} after it was ready", Self::SPAN);
      }

      return;
    }

    for blocker in blockers {
      if !self.late.iter().any(|seen| seen.is_like(&blocker)) {
        log::warn!("Level blocked again {since_ready:.1?} after it was ready: {blocker}");
        self.late.push(blocker);
      }
    }
  }

  /// Returns the blockers seen since the level was ready, one of each kind.
  #[cfg(test)]
  pub(crate) fn list_late(&self) -> &[LevelLoadBlocker] {
    &self.late
  }
}
