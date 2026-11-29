use std::time::Duration;

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformScancode, PlatformSize};

use crate::input::game_window_input::GameWindowInput;

fn event(kind: PlatformEventKind) -> PlatformEvent {
  PlatformEvent {
    at: Duration::from_millis(7),
    kind,
  }
}

/// A frame's worth of what the window delivers: its own news among a player's keys, text, mouse and focus.
fn delivered() -> Vec<PlatformEvent> {
  vec![
    event(PlatformEventKind::Key {
      scancode: PlatformScancode(26),
      is_down: true,
      is_repeat: false,
    }),
    event(PlatformEventKind::Resized {
      size: PlatformSize {
        width: 1280,
        height: 720,
      },
    }),
    event(PlatformEventKind::Text {
      text: String::from("w"),
    }),
    event(PlatformEventKind::MouseMoved {
      position: Some((10.0, 20.0)),
      dx: 3.0,
      dy: -1.0,
    }),
    event(PlatformEventKind::MouseButton {
      button: PlatformMouseButton::Left,
      is_down: true,
      x: 10.0,
      y: 20.0,
    }),
    event(PlatformEventKind::MouseWheel { dx: 0.0, dy: 1.0 }),
    event(PlatformEventKind::Focused { is_focused: false }),
    event(PlatformEventKind::Shown { is_shown: true }),
    event(PlatformEventKind::Quit),
  ]
}

#[test]
fn keeps_only_the_windows_own_news_where_its_input_is_ignored() {
  let mut events: Vec<PlatformEvent> = delivered();

  GameWindowInput::Ignored.filter(&mut events);

  assert_eq!(
    events,
    vec![
      event(PlatformEventKind::Resized {
        size: PlatformSize {
          width: 1280,
          height: 720,
        },
      }),
      event(PlatformEventKind::Shown { is_shown: true }),
      event(PlatformEventKind::Quit),
    ]
  );
}

#[test]
fn keeps_every_event_where_the_windows_input_is_taken() {
  let mut events: Vec<PlatformEvent> = delivered();

  GameWindowInput::Taken.filter(&mut events);

  assert_eq!(events, delivered());
}
