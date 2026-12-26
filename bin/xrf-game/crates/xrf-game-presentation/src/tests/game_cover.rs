use std::time::{Duration, Instant};

use xrf_game_objects::TeleportKind;
use xrf_renderer_contract::RenderSettleReport;

use crate::view::game_cover::GameCover;

fn settle(settled: u64) -> RenderSettleReport {
  RenderSettleReport {
    scene: 1,
    settled,
    is_hidden: false,
  }
}

fn cover_cut(cover: &mut GameCover, asked: Instant, cut: u64) {
  cover.ask(asked);

  assert_eq!(cover.take_teleport(Some(TeleportKind::Snap)), Some(TeleportKind::Cut));

  cover.number_cut(cut);
}

fn advance(cover: &mut GameCover, settled: u64, at: Instant) -> f32 {
  cover.advance(settle(settled), at);
  cover.get_fade(at)
}

#[test]
fn stands_whole_until_its_cut_settles_then_fades() {
  let mut cover: GameCover = GameCover::default();
  let asked: Instant = Instant::now();
  let at = |milliseconds: u64| asked + Duration::from_millis(milliseconds);

  assert!(advance(&mut cover, 4, asked).abs() < 1e-6, "none asked");

  cover_cut(&mut cover, asked, 5);

  assert!(
    (advance(&mut cover, 4, at(500)) - 1.0).abs() < 1e-6,
    "its cut drawn, owing work"
  );

  let lifted: Instant = at(600);

  assert!((advance(&mut cover, 5, lifted) - 1.0).abs() < 1e-6, "lifting from here");
  assert!(
    (cover.get_fade(lifted + GameCover::FADE / 2) - 0.5).abs() < 1e-3,
    "a frame drawn mid-fade"
  );
  assert!(advance(&mut cover, 5, lifted + GameCover::FADE).abs() < 1e-6);
  assert!(
    advance(&mut cover, 5, lifted + GameCover::FADE * 2).abs() < 1e-6,
    "gone"
  );
}

// An earlier jump's cut may be reported settled only after the cover starts, and must not lift it.
#[test]
fn fades_every_frame_whole_until_its_own_cut_settles() {
  let mut cover: GameCover = GameCover::default();
  let asked: Instant = Instant::now();
  let frame = |index: u32| asked + Duration::from_millis(33) * index;

  // Cut 3 was declared before the cover and is reported after it, before the cover's own jump is drawn.
  cover.ask(asked);

  for index in 0..5 {
    assert!(
      (advance(&mut cover, 3, frame(index)) - 1.0).abs() < 1e-6,
      "frame {index}, its jump not drawn"
    );
  }

  assert_eq!(cover.take_teleport(Some(TeleportKind::Snap)), Some(TeleportKind::Cut));

  cover.number_cut(4);

  for index in 5..20 {
    assert!(
      (advance(&mut cover, 3, frame(index)) - 1.0).abs() < 1e-6,
      "frame {index}, its cut unsettled"
    );
  }

  assert!(
    (advance(&mut cover, 4, frame(20)) - 1.0).abs() < 1e-6,
    "lifting from here"
  );
  assert!(advance(&mut cover, 4, frame(20) + GameCover::FADE).abs() < 1e-6);
}

#[test]
fn lifts_at_its_deadline_a_cover_whose_jump_never_settles() {
  let mut cover: GameCover = GameCover::default();
  let asked: Instant = Instant::now();
  let deadline: Instant = asked + GameCover::DEADLINE;

  cover_cut(&mut cover, asked, 2);

  assert!((advance(&mut cover, 1, asked + GameCover::DEADLINE / 2) - 1.0).abs() < 1e-6);
  assert!(
    (advance(&mut cover, 1, deadline) - 1.0).abs() < 1e-6,
    "fading from here"
  );
  assert!(advance(&mut cover, 1, deadline + GameCover::FADE).abs() < 1e-6);

  cover.ask(asked);
  cover.withdraw();

  assert!(cover.get_fade(asked).abs() < 1e-6, "withdrawn");
}

#[test]
fn takes_the_views_next_jump_for_its_own_cut() {
  let mut cover: GameCover = GameCover::default();
  let asked: Instant = Instant::now();

  assert_eq!(cover.take_teleport(Some(TeleportKind::Snap)), Some(TeleportKind::Snap));

  cover.ask(asked);
  cover.number_cut(7);

  assert_eq!(cover.take_teleport(None), None, "a frame with no jump");
  assert!(
    (advance(&mut cover, 7, asked) - 1.0).abs() < 1e-6,
    "a cut it did not take"
  );
  assert_eq!(cover.take_teleport(Some(TeleportKind::Snap)), Some(TeleportKind::Cut));

  cover.number_cut(8);

  assert_eq!(cover.take_teleport(Some(TeleportKind::Snap)), Some(TeleportKind::Snap));
}

// The old level may still draw and settle the arrival's jump, which must not lift the cover.
#[test]
fn covers_a_level_shown_anew_until_its_own_scene_settled_a_cut() {
  let mut cover: GameCover = GameCover::default();
  let asked: Instant = Instant::now();
  let at = |milliseconds: u64| asked + Duration::from_millis(milliseconds);

  cover.ask_level(asked);

  assert_eq!(
    cover.take_teleport(Some(TeleportKind::Snap)),
    Some(TeleportKind::Snap),
    "the place left behind keeps its own jump"
  );
  assert!((advance(&mut cover, 9, at(10)) - 1.0).abs() < 1e-6, "not shown yet");

  cover.show_level(at(20));

  assert!(
    (advance(&mut cover, 0, at(30)) - 1.0).abs() < 1e-6,
    "nothing of it settled"
  );
  assert!(
    (advance(&mut cover, 1, at(40)) - 1.0).abs() < 1e-6,
    "lifted, fading from now"
  );
  assert!(advance(&mut cover, 1, at(40) + GameCover::FADE / 2) < 1.0);
  assert!(advance(&mut cover, 1, at(40) + GameCover::FADE).abs() < 1e-6, "gone");
}

#[test]
fn counts_a_level_covers_deadline_from_its_showing() {
  let mut cover: GameCover = GameCover::default();
  let asked: Instant = Instant::now();
  let shown: Instant = asked + GameCover::DEADLINE;

  cover.ask_level(asked);
  cover.show_level(shown);

  assert!((advance(&mut cover, 0, shown + GameCover::DEADLINE / 2) - 1.0).abs() < 1e-6);

  cover.advance(settle(0), shown + GameCover::DEADLINE);

  assert!(advance(&mut cover, 0, shown + GameCover::DEADLINE + GameCover::FADE).abs() < 1e-6);
}
