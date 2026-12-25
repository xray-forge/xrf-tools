use clap::Parser;
use xrf_game_platform::{
  PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformPointer, PlatformScancode, PlatformSize,
};
use xrf_game_presentation::GameWindowInput;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::tests::fixtures::window_event;

/// Returns a frame of window events: window news among player keys, text, mouse and focus.
fn delivered() -> Vec<PlatformEvent> {
  vec![
    window_event(PlatformEventKind::Key {
      scancode: PlatformScancode(26),
      is_down: true,
      is_repeat: false,
    }),
    window_event(PlatformEventKind::Resized {
      size: PlatformSize {
        width: 1280,
        height: 720,
      },
    }),
    window_event(PlatformEventKind::Text {
      text: String::from("w"),
    }),
    window_event(PlatformEventKind::MouseMoved {
      position: Some(PlatformPointer { x: 10.0, y: 20.0 }),
      dx: 3.0,
      dy: -1.0,
    }),
    window_event(PlatformEventKind::MouseButton {
      button: PlatformMouseButton::Left,
      is_down: true,
      x: 10.0,
      y: 20.0,
    }),
    window_event(PlatformEventKind::MouseWheel { dx: 0.0, dy: 1.0 }),
    window_event(PlatformEventKind::Focused { is_focused: false }),
    window_event(PlatformEventKind::Shown { is_shown: true }),
    window_event(PlatformEventKind::Quit),
  ]
}

#[test]
fn keeps_only_the_windows_own_news_where_its_input_is_off() {
  let mut events: Vec<PlatformEvent> = delivered();

  GameWindowInput::of_playing(false).filter(&mut events);

  assert_eq!(
    events,
    vec![
      window_event(PlatformEventKind::Resized {
        size: PlatformSize {
          width: 1280,
          height: 720,
        },
      }),
      window_event(PlatformEventKind::Shown { is_shown: true }),
      window_event(PlatformEventKind::Quit),
    ]
  );
}

#[test]
fn keeps_every_event_where_the_windows_input_plays() {
  let mut events: Vec<PlatformEvent> = delivered();

  GameWindowInput::default().filter(&mut events);

  assert_eq!(events, delivered());
}

#[test]
fn plays_by_default_and_on_the_command_lines_default_and_stops_where_it_says_off() {
  let started = |line: &[&str]| -> bool {
    let Ok(GameLaunchPlan::Run(GameLaunchRun::Windowed(plan))) = GameLaunchPlan::parse_from(line) else {
      panic!("{line:?} opens a window");
    };

    GameWindowInput::from(plan.window.window_input).is_playing()
  };

  assert!(GameWindowInput::default().is_playing());
  assert!(started(&["xrf-game"]), "a game started by hand");
  assert!(started(&["xrf-game", "--mcp"]), "a game the bridge starts");
  assert!(started(&["xrf-game", "--window-input", "on"]));
  assert!(!started(&["xrf-game", "--mcp", "--window-input=off"]));
  assert!(
    GameArguments::try_parse_from(["xrf-game", "--no-window-input"]).is_err(),
    "the old flag is gone"
  );
  assert!(GameArguments::try_parse_from(["xrf-game", "--window-input", "maybe"]).is_err());
}

#[test]
fn switched_off_asks_once_to_let_go_of_what_is_held_and_shows_the_notice_until_on() {
  let mut window_input: GameWindowInput = GameWindowInput::default();

  assert_eq!(window_input.get_notice(), None);
  assert!(!window_input.set_playing(true), "on already");
  assert!(!window_input.take_release(), "nothing to let go while it plays");
  assert!(window_input.set_playing(false));
  assert_eq!(window_input.get_notice(), Some(GameWindowInput::NOTICE));
  assert!(
    window_input.take_release(),
    "what the layers hold is let go as it goes off"
  );
  assert!(!window_input.take_release(), "once");
  assert!(!window_input.set_playing(false), "off already");
  assert!(!window_input.take_release(), "nothing more to let go");
  assert!(window_input.set_playing(true));
  assert!(!window_input.take_release(), "turned on, nothing is let go");
  assert_eq!(window_input.get_notice(), None);
}

const F10: u16 = 67;
const LEFT_CONTROL: u16 = 224;
const LEFT_SHIFT: u16 = 225;
const RIGHT_CONTROL: u16 = 228;
const RIGHT_SHIFT: u16 = 229;
const W: u16 = 26;

/// Creates a window key event for `scancode` pressed or released, repeated when `is_repeat`.
fn key(scancode: u16, is_down: bool, is_repeat: bool) -> PlatformEvent {
  window_event(PlatformEventKind::Key {
    scancode: PlatformScancode(scancode),
    is_down,
    is_repeat,
  })
}

/// Returns the `events` `window_input` lets through and whether they asked for input back.
fn pass(window_input: &mut GameWindowInput, mut events: Vec<PlatformEvent>) -> (Vec<PlatformEvent>, bool) {
  let is_taken_back: bool = window_input.filter(&mut events);

  (events, is_taken_back)
}

#[test]
fn the_takeover_chord_asks_the_input_back_while_off_and_reaches_no_layer_nor_leaves_a_key_held() {
  for (control, shift) in [(LEFT_CONTROL, LEFT_SHIFT), (RIGHT_CONTROL, RIGHT_SHIFT)] {
    let mut window_input: GameWindowInput = GameWindowInput::of_playing(false);
    let (passed, is_taken_back) = pass(
      &mut window_input,
      vec![
        key(control, true, false),
        key(shift, true, false),
        key(F10, true, false),
      ],
    );

    assert!(is_taken_back);
    assert!(
      passed.is_empty(),
      "the chord is kept from the game, never seen as F10: {passed:?}"
    );

    // As the console's line, run by play, turns it on: the chord's keys let go after are kept from the layers, which
    // never saw them pressed, and the window's other keys play.
    window_input.set_playing(true);

    let (passed, is_taken_back) = pass(
      &mut window_input,
      vec![
        key(F10, true, true),
        key(F10, false, false),
        key(shift, false, false),
        key(W, true, false),
        key(control, false, false),
      ],
    );

    assert!(!is_taken_back);
    assert_eq!(passed, [key(W, true, false)]);

    // Let go, the same keys play again as any.
    let (passed, _) = pass(
      &mut window_input,
      vec![key(control, true, false), key(control, false, false)],
    );

    assert_eq!(passed, [key(control, true, false), key(control, false, false)]);
  }
}

#[test]
fn a_plain_f10_a_control_f10_a_repeat_or_keys_held_across_a_lost_focus_take_nothing_back() {
  for presses in [
    vec![key(F10, true, false)],
    vec![key(LEFT_CONTROL, true, false), key(F10, true, false)],
    vec![key(LEFT_SHIFT, true, false), key(F10, true, false)],
    vec![
      key(LEFT_CONTROL, true, false),
      key(LEFT_SHIFT, true, false),
      key(F10, true, true),
    ],
    vec![
      key(LEFT_CONTROL, true, false),
      key(LEFT_SHIFT, true, false),
      window_event(PlatformEventKind::Focused { is_focused: false }),
      key(F10, true, false),
    ],
    vec![
      key(LEFT_CONTROL, true, false),
      key(LEFT_SHIFT, true, false),
      key(LEFT_SHIFT, false, false),
      key(F10, true, false),
    ],
  ] {
    let mut window_input: GameWindowInput = GameWindowInput::of_playing(false);
    let (passed, is_taken_back) = pass(&mut window_input, presses.clone());

    assert!(!is_taken_back, "{presses:?}");
    assert!(passed.is_empty(), "nothing of the window's plays while off: {passed:?}");
  }
}

#[test]
fn the_chord_is_nothing_of_its_own_while_the_input_plays() {
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let chord: Vec<PlatformEvent> = vec![
    key(LEFT_CONTROL, true, false),
    key(LEFT_SHIFT, true, false),
    key(F10, true, false),
    key(F10, false, false),
  ];
  let (passed, is_taken_back) = pass(&mut window_input, chord.clone());

  assert!(!is_taken_back);
  assert_eq!(passed, chord, "its keys play as any, F10 among them");
}

#[test]
fn started_off_asks_nothing_let_go() {
  let mut window_input: GameWindowInput = GameWindowInput::from(GameWindowInputArgument::Off);

  assert!(!window_input.is_playing());
  assert!(!window_input.take_release(), "nothing was held before play");
}
