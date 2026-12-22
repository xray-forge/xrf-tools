use std::time::{Duration, Instant};

use crate::scene::level::load::level_audit::LevelAudit;
use crate::view::view_settle::ViewSettle;

/// What a view owed again in the seconds after a cut it drew settled, logged: the first frame whose shadow culls
/// refused claims, so lights filled in after the reveal, and the first whose histories owed warm-up frames, each once,
/// and that it owed nothing once the span passed. A level's own late arrivals are its audit's (`LevelAudit`); these
/// are the view's, which hold the settle but not the level's readiness. A newer cut on its way ends the span unlogged,
/// as what the view owes then is that cut's settle.
#[derive(Debug, Default)]
pub(crate) struct ViewAudit {
  /// The latest cut it saw settled (`ViewSettle::get_drawn`).
  drawn: u64,
  /// When the latest cut settled, while the span after it lasts.
  settled_at: Option<Instant>,
  /// Whether a frame's shadow culls refused claims since.
  is_claim_late: bool,
  /// Whether a frame's histories owed warm-up frames since.
  is_warm_up_late: bool,
}

impl ViewAudit {
  /// How long after a cut settled what a view owes counts as late, as long as a level's audit looks.
  pub(crate) const SPAN: Duration = LevelAudit::SPAN;

  /// Notes a submitted frame at `now`, landed in `settle`: a cut it settled starts the span afresh, and a newer cut on
  /// its way ends it; within it, how many claims its shadow culls refused (`refused`) and how many frames its histories
  /// still owed (`warm_up_frames`).
  pub(crate) fn audit(&mut self, settle: ViewSettle, refused: u32, warm_up_frames: u32, now: Instant) {
    if settle.get_drawn() != self.drawn {
      *self = Self {
        drawn: settle.get_drawn(),
        settled_at: Some(now),
        ..Self::default()
      };

      return;
    }

    if !settle.is_caught_up() {
      self.settled_at = None;

      return;
    }

    let Some(since) = self.settled_at.map(|settled_at| now.duration_since(settled_at)) else {
      return;
    };

    if since >= Self::SPAN {
      self.settled_at = None;

      if !self.is_late() {
        log::info!("View owed nothing in the {:.1?} after its cut settled", Self::SPAN);
      }

      return;
    }

    if refused > 0 && !self.is_claim_late {
      self.is_claim_late = true;
      log::warn!("View owed shadow work again {since:.1?} after its cut settled: {refused} claims refused");
    }

    if warm_up_frames > 0 && !self.is_warm_up_late {
      self.is_warm_up_late = true;
      log::warn!("View owed history again {since:.1?} after its cut settled: {warm_up_frames} warm-up frames");
    }
  }

  /// Ends the span unlogged, where the view owes work again for another reason.
  pub(crate) fn end(&mut self) {
    self.settled_at = None;
  }

  /// Whether it saw owed work since the latest cut settled.
  pub(crate) fn is_late(&self) -> bool {
    self.is_claim_late || self.is_warm_up_late
  }
}
