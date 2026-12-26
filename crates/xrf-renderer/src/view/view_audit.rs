use std::time::{Duration, Instant};

use crate::scene::level::load::level_audit::LevelAudit;
use crate::view::view_settle::ViewSettle;

/// Log of what a view owed again within `SPAN` after a drawn cut settled: the first frame whose shadow culls refused
/// claims, and the first whose histories owed warm-up frames.
///
/// Each is logged once, as is a span in which nothing was owed. A newer cut ends the span unlogged. A level's own late
/// arrivals are logged by `LevelAudit`.
#[derive(Debug, Default)]
pub(crate) struct ViewAudit {
  /// Latest cut seen settled (`ViewSettle::get_drawn`).
  drawn: u64,
  /// Time the latest cut settled, while its span lasts.
  settled_at: Option<Instant>,
  /// Whether a frame's shadow culls have refused claims since.
  is_claim_late: bool,
  /// Whether a frame's histories have owed warm-up frames since.
  is_warm_up_late: bool,
}

impl ViewAudit {
  /// Time after a settled cut in which owed work counts as late, the same as for a level's audit.
  pub(crate) const SPAN: Duration = LevelAudit::SPAN;

  /// Audits a submitted frame at `now`, after it landed in `settle`: a settled cut restarts the span, and a newer cut
  /// ends it.
  ///
  /// `refused` counts the claims its shadow culls refused, and `warm_up_frames` the frames its histories still owe.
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

  /// Ends the span unlogged, when the view owes work for another reason.
  pub(crate) fn end(&mut self) {
    self.settled_at = None;
  }

  /// Returns whether work was owed since the latest cut settled.
  pub(crate) fn is_late(&self) -> bool {
    self.is_claim_late || self.is_warm_up_late
  }
}
