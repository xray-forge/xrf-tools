use std::sync::{Arc, Mutex};

use xrf_renderer_contract::{RenderEventSink, RenderLoadReport, RenderSettleReport, RenderViewportEvent};

use crate::view::view_settle::ViewSettle;
use crate::viewport::viewport_page::ViewportPage;

struct KeptEvents(Arc<Mutex<Vec<RenderViewportEvent>>>);

impl RenderEventSink for KeptEvents {
  fn send(&self, event: RenderViewportEvent) -> bool {
    self.0.lock().expect("the events").push(event);

    true
  }
}

fn settle(declared: u64, is_whole: bool) -> ViewSettle {
  let mut settle: ViewSettle = ViewSettle::default();

  settle.see(declared);
  settle.set_scene_settleable(true);
  settle.land(is_whole, 0);

  settle
}

// A frame settles its host's latest cut only where its caches drew whole; after a refused claim, the next whole frame
// settles the latest cut it drew, by the host's number.
#[test]
fn lands_the_numbered_cut_a_whole_frame_drew_after() {
  let mut settle: ViewSettle = ViewSettle::default();

  settle.set_scene_settleable(true);
  settle.see(2);
  settle.land(false, 0);

  assert_eq!(settle.get_drawn(), 0, "a frame owing work");

  settle.see(3);
  settle.land(true, 0);

  assert_eq!(settle.get_drawn(), 3);
}

// A frame prepared while part of its scene was loading settles nothing, so a cover lifted on its cut never shows an
// unfinished place.
#[test]
fn lands_nothing_of_a_frame_prepared_before_its_scene_stood_ready() {
  let mut settle: ViewSettle = ViewSettle::default();

  settle.see(1);
  settle.set_scene_settleable(false);
  settle.land(true, 0);

  assert_eq!(settle.get_drawn(), 0);
}

// A whole frame whose histories still owe frames settles nothing; the frame that completes them does.
#[test]
fn lands_nothing_until_its_histories_warm_up() {
  let mut settle: ViewSettle = ViewSettle::default();

  settle.set_scene_settleable(true);
  settle.see(1);
  settle.land(true, 2);

  assert_eq!(settle.get_drawn(), 0, "histories owing frames");

  settle.land(true, 0);

  assert_eq!(settle.get_drawn(), 1);
}

// The page reports a cut settled only for a scene ready both when the frame was prepared and now. It keeps what settled
// while the scene is not ready, repeats nothing unchanged, and starts a new scene with none settled.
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
    report: RenderSettleReport {
      scene,
      settled,
      is_hidden: false,
    },
  };

  page.tell_settle(settle(2, true), &load(1, true), false);
  page.tell_settle(settle(2, true), &load(1, true), false);
  page.tell_settle(settle(2, true), &load(1, true), false);
  page.tell_settle(settle(3, true), &load(1, false), false);
  page.tell_settle(settle(4, true), &load(2, true), false);
  page.tell_settle(settle(4, true), &load(2, true), false);

  assert_eq!(
    *events.lock().expect("the events"),
    vec![told(1, 2), told(2, 4)],
    "the first ready frame of each scene settles it"
  );
}

// The page reports whether its view is drawn, so a host waits on readiness alone while nothing is drawn, and on a drawn
// cut again after.
#[test]
fn tells_while_its_view_is_hidden() {
  let events: Arc<Mutex<Vec<RenderViewportEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let mut page: ViewportPage = ViewportPage::new(Box::new(KeptEvents(Arc::clone(&events))));
  let load: RenderLoadReport = RenderLoadReport {
    scene: 1,
    is_ready: true,
    ..RenderLoadReport::default()
  };
  let told = |settled: u64, is_hidden: bool| RenderViewportEvent::Settle {
    report: RenderSettleReport {
      scene: 1,
      settled,
      is_hidden,
    },
  };

  page.tell_settle(ViewSettle::default(), &load, true);
  page.tell_settle(ViewSettle::default(), &load, true);
  page.tell_settle(settle(1, true), &load, false);
  page.tell_hidden(false);
  page.tell_hidden(true);
  page.tell_hidden(true);

  assert_eq!(
    *events.lock().expect("the events"),
    vec![told(0, true), told(1, false), told(1, true)],
    "hidden from the start, then drawn, then hidden with no scene shown"
  );
}
