//! Way of the player's eye to a sight and off it.

use xrf_game_state::GameHandFrame;

use crate::tests::fixtures::aimed_rifle;
use crate::view::game_sight_view::GameSightView;

#[test]
fn magnifies_as_the_sights_rise_and_eases_back_even_with_the_weapon_put_away() {
  let hand: GameHandFrame = aimed_rifle(4.0, 0.2);
  let mut lowered: GameHandFrame = hand.clone();
  let mut view: GameSightView = GameSightView::default();
  let mut magnifications: Vec<f32> = Vec::new();

  lowered.hand.is_aiming = false;
  view.advance(Some(&lowered), 0.1);
  assert_eq!(view, GameSightView::default());

  for _ in 0..5 {
    view.advance(Some(&hand), 0.05);
    magnifications.push(view.get_magnification());
  }

  assert!(magnifications.is_sorted(), "{magnifications:?}");
  assert!(
    (magnifications[1] - 2.0).abs() < 1e-4,
    "half the way is half the zoom: {magnifications:?}"
  );
  assert_eq!(magnifications[4], 4.0);

  view.advance(None, 0.1);
  assert!((view.get_magnification() - 2.0).abs() < 1e-4);
  view.advance(None, 0.15);
  assert_eq!(view, GameSightView::default());
}

#[test]
fn eases_to_the_magnification_of_another_zoom_step() {
  let mut hand: GameHandFrame = aimed_rifle(4.0, 0.2);
  let mut view: GameSightView = GameSightView::default();

  view.advance(Some(&hand), 1.0);
  hand.sight.as_mut().expect("a sight").magnification = 2.0;
  view.advance(Some(&hand), 0.02);

  let eased: f32 = view.get_magnification();

  assert!((2.5..3.9).contains(&eased), "{eased}");
  view.advance(Some(&hand), 1.0);
  assert!((view.get_magnification() - 2.0).abs() < 1e-4);
}
