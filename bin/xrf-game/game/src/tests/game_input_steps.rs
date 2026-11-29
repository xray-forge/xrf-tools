use std::time::{Duration, Instant};

use xrf_game_mcp::GameInput;
use xrf_game_platform::{PlatformEventKind, PlatformMouseButton};

use crate::control::game_input_steps::GameInputSteps;
use crate::control::scheduled_input::ScheduledInput;

#[test]
fn waits_space_the_steps_and_a_last_wait_moves_the_end() {
  let start: Instant = Instant::now();
  let mut due: Instant = start;
  let scheduled: Vec<ScheduledInput> = GameInputSteps::read(
    vec![
      GameInput::Text {
        text: String::from("a"),
      },
      GameInput::Wait { ms: 100 },
      GameInput::Click {
        x: 1.0,
        y: 2.0,
        button: None,
      },
      GameInput::Wait { ms: 50 },
    ],
    &mut due,
  )
  .expect("the steps read");
  let offsets: Vec<Duration> = scheduled.iter().map(|input| input.due - start).collect();

  assert_eq!(
    offsets,
    [Duration::ZERO, Duration::from_millis(100), Duration::from_millis(100)]
  );
  assert!(matches!(
    scheduled[1].kind,
    PlatformEventKind::MouseButton { is_down: true, .. }
  ));
  assert_eq!(due - start, Duration::from_millis(150));
}

#[test]
fn refuses_waits_past_the_longest_and_unknown_buttons_by_the_reason_alone() {
  let mut due: Instant = Instant::now();
  let longest: u64 = u64::try_from(GameInputSteps::LONGEST.as_millis()).expect("it fits");

  assert_eq!(
    GameInputSteps::read(vec![GameInput::Wait { ms: longest + 1 }], &mut due).err(),
    Some(String::from("the waits run past 20 s"))
  );
  assert_eq!(
    GameInputSteps::read(
      vec![GameInput::Click {
        x: 0.0,
        y: 0.0,
        button: Some(String::from("thumb")),
      }],
      &mut due,
    )
    .err(),
    Some(String::from("no mouse button 'thumb'; left, right or middle"))
  );
  assert!(
    GameInputSteps::read(
      vec![GameInput::Press {
        key: String::from("Nope"),
      }],
      &mut due,
    )
    .is_err_and(|reason| reason.starts_with("SDL names no key 'Nope'"))
  );
  assert!(
    GameInputSteps::read(
      vec![GameInput::Drag {
        x: 0.0,
        y: 0.0,
        to_x: 1.0,
        to_y: 1.0,
        button: None,
        ms: Some(longest + 1),
      }],
      &mut due,
    )
    .is_err(),
    "a drag's time counts as a wait"
  );
}

#[test]
fn refuses_a_wait_or_a_drag_longer_than_any_instant_holds_without_laying_it_out() {
  let mut due: Instant = Instant::now();

  assert_eq!(
    GameInputSteps::read(vec![GameInput::Wait { ms: u64::MAX }], &mut due).err(),
    Some(String::from("the waits run past 20 s"))
  );
  assert_eq!(
    GameInputSteps::read(
      vec![GameInput::Drag {
        x: 0.0,
        y: 0.0,
        to_x: 1.0,
        to_y: 1.0,
        button: None,
        ms: Some(u64::MAX),
      }],
      &mut due,
    )
    .err(),
    Some(String::from("the waits run past 20 s"))
  );
}

#[test]
fn holds_a_button_from_its_down_to_its_up_each_one_event() {
  let start: Instant = Instant::now();
  let mut due: Instant = start;
  let scheduled: Vec<ScheduledInput> = GameInputSteps::read(
    vec![
      GameInput::MouseDown {
        x: 5.0,
        y: 6.0,
        button: Some(String::from("right")),
      },
      GameInput::Wait { ms: 50 },
      GameInput::MouseUp {
        x: 7.0,
        y: 8.0,
        button: Some(String::from("right")),
      },
    ],
    &mut due,
  )
  .expect("the steps read");
  let kinds: Vec<PlatformEventKind> = scheduled.iter().map(|input| input.kind.clone()).collect();

  assert_eq!(
    kinds,
    [
      PlatformEventKind::MouseButton {
        button: PlatformMouseButton::Right,
        is_down: true,
        x: 5.0,
        y: 6.0,
      },
      PlatformEventKind::MouseButton {
        button: PlatformMouseButton::Right,
        is_down: false,
        x: 7.0,
        y: 8.0,
      },
    ]
  );
  assert_eq!(scheduled[1].due - scheduled[0].due, Duration::from_millis(50));
}

#[test]
fn expands_a_drag_to_a_down_moves_at_distinct_instants_and_an_up_and_plays_what_follows_after_it() {
  let start: Instant = Instant::now();
  let mut due: Instant = start;
  let scheduled: Vec<ScheduledInput> = GameInputSteps::read(
    vec![
      GameInput::Drag {
        x: 100.0,
        y: 50.0,
        to_x: 200.0,
        to_y: 50.0,
        button: None,
        ms: None,
      },
      GameInput::Text {
        text: String::from("after"),
      },
    ],
    &mut due,
  )
  .expect("the steps read");
  let (text, drag): (&ScheduledInput, &[ScheduledInput]) = scheduled.split_last().expect("events");

  // The pointer is placed at the start, then pressed there, in a later frame.
  assert_eq!(
    drag[0].kind,
    PlatformEventKind::MouseMoved {
      position: Some((100.0, 50.0)),
      dx: 0.0,
      dy: 0.0,
    }
  );
  assert_eq!(
    drag[1].kind,
    PlatformEventKind::MouseButton {
      button: PlatformMouseButton::Left,
      is_down: true,
      x: 100.0,
      y: 50.0,
    }
  );

  let (up, moves): (&ScheduledInput, &[ScheduledInput]) = drag[2..].split_last().expect("the release");

  assert_eq!(
    up.kind,
    PlatformEventKind::MouseButton {
      button: PlatformMouseButton::Left,
      is_down: false,
      x: 200.0,
      y: 50.0,
    }
  );
  assert!(moves.len() > 1, "the way is walked in steps: {}", moves.len());

  let mut travelled: f32 = 0.0;

  for input in moves {
    let PlatformEventKind::MouseMoved {
      position: Some((x, y)),
      dx,
      dy,
    } = input.kind
    else {
      panic!("a move between the press and the release: {:?}", input.kind);
    };

    travelled += dx;

    assert_eq!(y, 50.0);
    assert_eq!(dy, 0.0);
    assert!(
      (x - (100.0 + travelled)).abs() < 1e-3,
      "each move carries its own motion"
    );
  }

  assert!((travelled - 100.0).abs() < 1e-3);

  // Every event a step after the one before, so each lands in a frame of its own.
  for pair in drag.windows(2) {
    assert!(
      pair[1].due - pair[0].due >= GameInputSteps::DRAG_STEP,
      "{:?}",
      pair[1].due - pair[0].due
    );
  }

  assert!(up.due - drag[1].due >= GameInputSteps::DRAG, "the drag takes its time");
  assert_eq!(text.due, up.due, "what follows comes once it let go");
  assert_eq!(due, up.due);
}

#[test]
fn a_move_names_a_place_only_with_both_coordinates() {
  let mut due: Instant = Instant::now();
  let read = |x: Option<f32>, y: Option<f32>, due: &mut Instant| {
    GameInputSteps::read(
      vec![GameInput::Move {
        dx: 3.0,
        dy: -1.0,
        x,
        y,
      }],
      due,
    )
  };

  assert_eq!(
    read(None, None, &mut due).expect("a turn").remove(0).kind,
    PlatformEventKind::MouseMoved {
      position: None,
      dx: 3.0,
      dy: -1.0,
    }
  );
  assert_eq!(
    read(Some(10.0), Some(20.0), &mut due).expect("a place").remove(0).kind,
    PlatformEventKind::MouseMoved {
      position: Some((10.0, 20.0)),
      dx: 3.0,
      dy: -1.0,
    }
  );
  assert!(read(Some(10.0), None, &mut due).is_err());
}
