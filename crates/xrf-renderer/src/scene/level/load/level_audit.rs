use std::time::Duration;

use crate::scene::level::load::level_hold::LevelHold;

/// What holds a level outside its load's course, logged: what still held it when it stopped opening unready, once, and
/// what held it again in the seconds after it first stood ready, each kind once as it first shows. A load that
/// declared itself ready early lets its last arrivals pop into view, which this tells apart from what play asks for
/// later.
#[derive(Debug, Default)]
pub(crate) struct LevelAudit {
  /// The holds seen since it stood ready, one of each kind.
  late: Vec<LevelHold>,
  is_done: bool,
  /// Whether it logged what held the level when it stopped opening unready.
  is_overdue_noted: bool,
}

impl LevelAudit {
  /// How long after a level first stands ready what holds it counts as a late arrival of its load.
  pub(crate) const SPAN: Duration = Duration::from_secs(5);

  /// Whether it still audits, `since_ready` after the level first stood ready, and so needs this frame's holds.
  pub(crate) fn is_auditing(&self, since_ready: Duration) -> bool {
    !self.is_done && since_ready < Self::SPAN
  }

  /// Whether the level stopped opening unready and what held it then is not logged yet.
  pub(crate) fn is_overdue_unnoted(&self) -> bool {
    !self.is_overdue_noted
  }

  /// Logs once what still holds a level that stopped opening `after` its scene was made, unready: from then on it
  /// streams at play's pace and is drawn as it is.
  pub(crate) fn note_overdue(&mut self, after: Duration, holds: &[LevelHold]) {
    if self.is_overdue_noted {
      return;
    }

    self.is_overdue_noted = true;

    let holds: Vec<String> = holds.iter().map(LevelHold::to_string).collect();

    log::warn!(
      "Level stopped opening {after:.1?} after its scene was made, before it is whole: {}",
      holds.join(", ")
    );
  }

  /// Notes this frame's `holds`, `since_ready` after the level first stood ready: logs each kind the first time it
  /// shows, and once `SPAN` passed, whether anything arrived late at all.
  pub(crate) fn audit(&mut self, since_ready: Duration, holds: Vec<LevelHold>) {
    if self.is_done {
      return;
    }

    if since_ready >= Self::SPAN {
      self.is_done = true;

      if self.late.is_empty() {
        log::info!("Level held by nothing in the {:.1?} after it stood ready", Self::SPAN);
      }

      return;
    }

    for hold in holds {
      if !self.late.iter().any(|seen| seen.is_like(&hold)) {
        log::warn!("Level held again {since_ready:.1?} after it stood ready: {hold}");
        self.late.push(hold);
      }
    }
  }

  /// The holds seen since the level stood ready, one of each kind.
  #[cfg(test)]
  pub(crate) fn list_late(&self) -> &[LevelHold] {
    &self.late
  }
}
