use std::time::Duration;

use crate::scene::level::load::level_load_blocker::LevelLoadBlocker;

/// What blocks a level outside its load's course, logged: what still blocked it when it timed out opening unready,
/// once, and what blocked it again in the seconds after it was first ready, each kind once as it first shows. A load
/// that declared itself ready early lets its last arrivals pop into view, which this tells apart from what play asks
/// for later.
#[derive(Debug, Default)]
pub(crate) struct LevelAudit {
  /// The blockers seen since it was ready, one of each kind.
  late: Vec<LevelLoadBlocker>,
  is_done: bool,
  /// Whether it warned what blocked the level when its opening timed out unready.
  has_warned_timeout: bool,
}

impl LevelAudit {
  /// How long after a level is first ready what blocks it counts as a late arrival of its load.
  pub(crate) const SPAN: Duration = Duration::from_secs(5);

  /// Whether it still audits, `since_ready` after the level was first ready, and so needs this frame's blockers.
  pub(crate) fn is_auditing(&self, since_ready: Duration) -> bool {
    !self.is_done && since_ready < Self::SPAN
  }

  /// Whether it warned what blocked the level when its opening timed out unready.
  pub(crate) fn has_warned_timeout(&self) -> bool {
    self.has_warned_timeout
  }

  /// Logs once what still blocks a level that stopped opening `after` its scene was made, unready: from then on it
  /// streams at play's pace and is drawn as it is.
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

  /// Notes this frame's `blockers`, `since_ready` after the level was first ready: logs each kind the first time it
  /// shows, and once `SPAN` passed, whether anything arrived late at all.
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

  /// The blockers seen since the level was ready, one of each kind.
  #[cfg(test)]
  pub(crate) fn list_late(&self) -> &[LevelLoadBlocker] {
    &self.late
  }
}
