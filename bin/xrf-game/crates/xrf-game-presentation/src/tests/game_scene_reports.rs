use xrf_renderer_contract::{RenderLoadReport, RenderSceneId, RenderSettleReport};

use crate::render::game_scene_reports::GameSceneReports;

fn load(scene: u32, is_ready: bool) -> RenderLoadReport {
  RenderLoadReport {
    scene,
    is_ready,
    ..RenderLoadReport::default()
  }
}

fn settle(scene: u32, settled: u64) -> RenderSettleReport {
  RenderSettleReport {
    scene,
    settled,
    is_hidden: false,
  }
}

/// Reports of scene 7, shown ready with its cut 3 settled.
fn shown() -> GameSceneReports {
  let mut reports: GameSceneReports = GameSceneReports::default();

  reports.show(Some(RenderSceneId(7)), 0);
  reports.take_load(load(7, true));
  reports.take_settle(settle(7, 3));

  reports
}

#[test]
fn tells_the_first_ready_report_and_each_settled_cut_of_the_shown_scene() {
  let mut reports: GameSceneReports = GameSceneReports::default();

  assert!(!reports.take_load(load(7, true)), "no scene shows yet");

  reports.show(Some(RenderSceneId(8)), 3);

  assert!(!reports.take_load(load(8, false)));
  assert!(reports.take_load(load(8, true)));
  assert!(!reports.take_load(load(8, true)));
  assert!(reports.take_settle(settle(8, 4)));
  assert!(!reports.take_settle(settle(8, 4)));
}

#[test]
fn reads_nothing_of_a_scene_no_longer_shown() {
  let mut reports: GameSceneReports = shown();

  assert!(reports.is_ready());
  assert_eq!(reports.get_settle(), settle(7, 3));

  reports.show(Some(RenderSceneId(8)), 3);

  assert!(!reports.is_ready());
  assert_eq!(reports.get_load(), None);
  assert_eq!(reports.get_settle(), RenderSettleReport::default());
}

#[test]
fn keeps_a_scene_ready_that_is_hidden_and_shown_again_and_waits_for_its_next_cut() {
  let mut reports: GameSceneReports = shown();

  reports.show(None, 0);

  assert!(!reports.is_ready());

  // The renderer repeats no report of the scene, which did not change for it.
  reports.show(Some(RenderSceneId(7)), 4);

  assert!(reports.is_ready());
  assert_eq!(reports.get_settle(), settle(7, 0));
  assert!(
    !reports.take_settle(settle(7, 4)),
    "a frame drawn before settles the last cut declared before"
  );
  assert_eq!(reports.get_settle(), settle(7, 0));
  assert!(reports.take_settle(settle(7, 5)));
  assert_eq!(reports.get_settle(), settle(7, 5));
}
