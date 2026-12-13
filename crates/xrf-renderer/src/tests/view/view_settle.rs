use std::sync::{Arc, Mutex};

use xrf_renderer_contract::{RenderEventSink, RenderLoadReport, RenderSettleReport, RenderViewportEvent};

use crate::view::view_settle::ViewSettle;
use crate::viewport::viewport_page::ViewportPage;

/// A page's events, kept for reading.
struct KeptEvents(Arc<Mutex<Vec<RenderViewportEvent>>>);

impl RenderEventSink for KeptEvents {
  fn send(&self, event: RenderViewportEvent) -> bool {
    self.0.lock().expect("the events").push(event);

    true
  }
}

/// A view whose frame drew after the host's cut `declared`, whole or not, then landed.
fn settle(declared: u64, is_whole: bool) -> ViewSettle {
  let mut settle: ViewSettle = ViewSettle::default();

  settle.see(declared);
  settle.land(is_whole);

  settle
}

// A frame drew its host's latest cut only where its caches drew whole; one that refused a claim lands nothing, and the
// next whole one lands the latest cut it drew after, by the host's number.
#[test]
fn lands_the_numbered_cut_a_whole_frame_drew_after() {
  let mut settle: ViewSettle = ViewSettle::default();

  settle.see(2);
  settle.land(false);

  assert_eq!(settle.get_drawn(), 0, "a frame owing work");

  settle.see(3);
  settle.land(true);

  assert_eq!(settle.get_drawn(), 3);
}

// The page tells a cut settled once its view drew it whole after the scene already stood ready, so no part arrived
// during the frame, keeps what settled while the scene is not ready, tells nothing unchanged, and starts a scene newly
// shown with none settled.
#[test]
fn tells_a_cut_settled_while_its_scene_is_ready() {
  let events: Arc<Mutex<Vec<RenderViewportEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let mut page: ViewportPage = ViewportPage::new(Box::new(KeptEvents(Arc::clone(&events))));
  let load = |scene: u32, is_ready: bool| RenderLoadReport {
    scene,
    is_ready,
    ..RenderLoadReport::default()
  };
  let told = |scene: u32, settled: u64| RenderViewportEvent::Settle {
    report: RenderSettleReport { scene, settled },
  };

  page.tell_settle(settle(2, true), &load(1, true));
  page.tell_settle(settle(2, true), &load(1, true));
  page.tell_settle(settle(2, true), &load(1, true));
  page.tell_settle(settle(3, true), &load(1, false));
  page.tell_settle(settle(4, true), &load(2, true));
  page.tell_settle(settle(4, true), &load(2, true));

  assert_eq!(
    *events.lock().expect("the events"),
    vec![told(1, 0), told(1, 2), told(2, 0), told(2, 4)],
    "the first ready frame of each scene waits a frame"
  );
}
