use std::time::Duration;

use xrf_game_platform::{PlatformEvent, PlatformEventKind};

use crate::input::game_background::GameBackground;
use crate::input::game_window_input::GameWindowInput;

fn event(kind: PlatformEventKind) -> PlatformEvent {
  PlatformEvent {
    at: Duration::from_millis(7),
    kind,
  }
}

fn focused(is_focused: bool) -> PlatformEvent {
  event(PlatformEventKind::Focused { is_focused })
}

fn shown(is_shown: bool) -> PlatformEvent {
  event(PlatformEventKind::Shown { is_shown })
}

#[test]
fn goes_into_the_background_when_the_window_loses_focus_or_hides_and_back_when_both_return() {
  let window_input: GameWindowInput = GameWindowInput::default();
  let mut background: GameBackground = GameBackground::of_state(true, true);

  assert!(!background.is_background(&window_input));

  background.follow(&[focused(false)]);
  assert!(background.is_background(&window_input));

  background.follow(&[focused(true), shown(false)]);
  assert!(background.is_background(&window_input));

  // The last of several events in one frame stands.
  background.follow(&[shown(true), focused(false), focused(true)]);
  assert!(!background.is_background(&window_input));
}

#[test]
fn starts_in_the_background_from_a_window_not_yet_focused() {
  assert!(GameBackground::of_state(false, true).is_background(&GameWindowInput::default()));
  assert!(GameBackground::of_state(true, false).is_background(&GameWindowInput::default()));
}

#[test]
fn is_never_in_the_background_while_window_input_is_off_and_finds_the_window_as_it_stands_when_on() {
  let mut window_input: GameWindowInput = GameWindowInput::of_playing(false);
  let mut background: GameBackground = GameBackground::of_state(true, true);

  // Followed before window input drops the focus events while off.
  background.follow(&[focused(false)]);
  assert!(!background.is_background(&window_input));

  window_input.set_playing(true);
  assert!(background.is_background(&window_input));

  window_input.set_playing(false);
  assert!(!background.is_background(&window_input));
}

#[test]
fn tells_the_first_state_and_each_change_after_once() {
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let mut background: GameBackground = GameBackground::of_state(true, true);

  assert_eq!(background.take_change(&window_input), Some(false));
  assert_eq!(background.take_change(&window_input), None);

  background.follow(&[focused(false)]);
  assert_eq!(background.take_change(&window_input), Some(true));
  assert_eq!(background.take_change(&window_input), None);

  // Window input switched off by a console line brings the game back with no window event.
  window_input.set_playing(false);
  assert_eq!(background.take_change(&window_input), Some(false));

  // Focus coming back while off changes nothing told.
  background.follow(&[focused(true)]);
  assert_eq!(background.take_change(&window_input), None);
}
