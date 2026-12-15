use std::time::{Duration, Instant};

use xrf_game_objects::TeleportKind;
use xrf_renderer_contract::RenderSettleReport;

use crate::view::game_cover::GameCover;

/// The renderer's report that numbered cut `settled` settled.
fn settle(settled: u64) -> RenderSettleReport {
  RenderSettleReport {
    scene: 1,
    settled,
    is_hidden: false,
  }
}

/// Asks `cover` at `asked` and draws its jump as the cut numbered `cut`.
fn cover_cut(cover: &mut GameCover, asked: Instant, cut: u64) {
  cover.ask(asked);

  assert_eq!(cover.take_teleport(Some(TeleportKind::Snap)), Some(TeleportKind::Cut));

  cover.number_cut(cut);
}

/// Advances `cover` to `at` against `settled`, answering the fade a frame drawn then carries.
fn advance(cover: &mut GameCover, settled: u64, at: Instant) -> f32 {
  cover.advance(settle(settled), at);
  cover.get_fade(at)
}

// A cover stands whole across its jump, however long its cut takes to settle within the deadline, and fades back over
// its fade once that cut settled.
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

// The race a count would lose: an earlier jump's cut, drawn and settled but reported only after the cover was asked,
// never lifts it, so every frame from the ask carries a whole fade until its own cut settles.
#[test]
fn fades_every_frame_whole_until_its_own_cut_settles() {
  let mut cover: GameCover = GameCover::default();
  let asked: Instant = Instant::now();
  let frame = |index: u32| asked + Duration::from_millis(33) * index;

  // Cut 3 was declared before the ask; its report comes after, before the cover's jump is drawn at all.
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

// A jump that never settles lifts its cover at the deadline; one withdrawn takes it down at once.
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

// While a cover awaits its jump, the view's next jump is drawn as a cut, a snap included; the one after it, and every
// one once no cover stands, keeps its own kind, and a cut it did not take is never its own.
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
