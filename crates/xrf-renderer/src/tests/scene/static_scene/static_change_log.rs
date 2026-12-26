//! Change log of the scene, which tells a cache drawn at an earlier count whether anything it holds changed since.

use xrf_math::glam::Vec4;

use crate::scene::static_scene::static_change_log::StaticChangeLog;

#[test]
fn finds_a_change_only_where_its_sphere_is_touched() {
  let mut log: StaticChangeLog = StaticChangeLog::default();

  log.note(Vec4::new(10.0, 0.0, 0.0, 1.0));

  let since: usize = log.get_count();

  log.note(Vec4::new(20.0, 0.0, 0.0, 1.0));

  assert_eq!(log.get_count(), since + 1);
  assert!(log.is_changed_since(since, |sphere| sphere.x > 15.0));
  assert!(
    !log.is_changed_since(since, |sphere| sphere.x < 15.0),
    "the change before `since` is not asked about"
  );
  assert!(
    !log.is_changed_since(log.get_count(), |_| true),
    "nothing changed since now"
  );
}

#[test]
fn never_finds_a_change_standing_nowhere() {
  let mut log: StaticChangeLog = StaticChangeLog::default();

  log.note(Vec4::new(0.0, 0.0, 0.0, -1.0));

  assert!(!log.is_changed_since(0, |_| true));
}

// The log cannot tell what changed for a cache older than its oldest entry, so everything counts as changed.
#[test]
fn counts_everything_changed_past_what_the_log_keeps() {
  let mut log: StaticChangeLog = StaticChangeLog::default();

  for _ in 0..=StaticChangeLog::KEPT {
    log.note(Vec4::new(0.0, 0.0, 0.0, 1.0));
  }

  assert!(log.is_changed_since(0, |_| false));
  assert!(
    !log.is_changed_since(1, |_| false),
    "a cache within the log's reach is asked as usual"
  );
}
