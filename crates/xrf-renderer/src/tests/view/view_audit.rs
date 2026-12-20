use std::time::{Duration, Instant};

use crate::view::view_audit::ViewAudit;
use crate::view::view_settle::ViewSettle;

/// A view that saw the host's cut `declared` and settled `drawn`, the latest it drew whole and warmed.
fn settle(declared: u64, drawn: u64) -> ViewSettle {
  let mut settle: ViewSettle = ViewSettle::default();

  settle.set_scene_ready(true);
  settle.see(drawn);
  settle.land(true, 0);
  settle.see(declared);

  settle
}

// Owed work after a cut settled counts as late within the span, a later settle starts the span afresh, and past the
// span nothing counts.
#[test]
fn notes_owed_work_within_the_span_after_a_settled_cut() {
  let start: Instant = Instant::now();
  let at = |seconds: u64| start + Duration::from_secs(seconds);
  let mut audit: ViewAudit = ViewAudit::default();

  audit.audit(settle(1, 0), 3, 0, at(0));

  assert!(!audit.is_late(), "nothing settled yet");

  audit.audit(settle(1, 1), 0, 0, at(0));
  audit.audit(settle(1, 1), 0, 0, at(1));

  assert!(!audit.is_late(), "a whole, warmed frame");

  audit.audit(settle(1, 1), 2, 0, at(1));

  assert!(audit.is_late(), "refused claims after the settle");

  audit.audit(settle(2, 2), 0, 0, at(2));

  assert!(!audit.is_late(), "a new settle starts afresh");

  audit.audit(settle(2, 2), 0, 0, at(2) + ViewAudit::SPAN);
  audit.audit(settle(2, 2), 0, 4, at(3) + ViewAudit::SPAN);

  assert!(!audit.is_late(), "past the span");
}

// A newer cut on its way ends the span: the warm-up it owes is its own settle's, never late work of the cut before.
#[test]
fn ends_its_span_once_a_newer_cut_is_on_its_way() {
  let start: Instant = Instant::now();
  let mut audit: ViewAudit = ViewAudit::default();

  audit.audit(settle(1, 1), 0, 0, start);
  audit.audit(settle(2, 1), 0, 9, start + Duration::from_secs(1));

  assert!(!audit.is_late());
}
