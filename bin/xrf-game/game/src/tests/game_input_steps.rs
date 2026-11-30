use std::time::{Duration, Instant};

use xrf_game_developer::{DeveloperBuild, DeveloperLayer, DeveloperView};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopStepper};
use xrf_game_mcp::GameInput;
use xrf_game_movement::{MovementAction, MovementCamera, MovementCommand, MovementInput, MovementInputKind};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformScancode};
use xrf_math::glam::Vec3;

use crate::control::game_input_steps::GameInputSteps;
use crate::control::scheduled_input::ScheduledInput;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_input::GamePlayerInput;
use crate::layer::game_player_situation::GamePlayerSituation;
use crate::state::game_command::GameCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::tests::fixtures::walking_state;
use crate::view::game_viewpoint::GameViewpoint;

/// The input settings' radians a mouse count.
const SENSITIVITY: f32 = 0.0025;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// The steps `inputs` play from `start`, read, and where they end.
fn read_from(start: Instant, inputs: Vec<GameInput>) -> (Vec<ScheduledInput>, Instant) {
  let mut due: Instant = start;
  let scheduled: Vec<ScheduledInput> = GameInputSteps::read(inputs, &mut due).expect("the steps read");

  (scheduled, due)
}

/// The events of `scheduled` grouped by the instant they fall due, in order: what each frame delivering them takes.
fn group_by_due(scheduled: Vec<ScheduledInput>) -> Vec<Vec<PlatformEventKind>> {
  let mut frames: Vec<(Instant, Vec<PlatformEventKind>)> = Vec::new();

  for input in scheduled {
    match frames.last_mut() {
      Some((due, kinds)) if *due == input.due => kinds.push(input.kind),
      _ => frames.push((input.due, vec![input.kind])),
    }
  }

  frames.into_iter().map(|(_, kinds)| kinds).collect()
}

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

#[test]
fn spreads_a_turn_over_its_time_in_motions_a_tick_apart_that_sum_exactly_to_the_turn_and_plays_what_follows_after() {
  for (dx, dy, ms) in [
    (628.3, -41.7, None),
    (-1.0 / 3.0, 2.0 / 7.0, Some(1_234)),
    (100_000.0, 7.0, Some(25)),
    (5.0, 0.0, Some(0)),
  ] {
    let start: Instant = Instant::now();
    let (scheduled, end): (Vec<ScheduledInput>, Instant) = read_from(
      start,
      vec![
        GameInput::Turn { dx, dy, ms },
        GameInput::Text {
          text: String::from("after"),
        },
      ],
    );
    let length: Duration = ms.map_or(GameInputSteps::TURN, Duration::from_millis);
    let (text, motions): (&ScheduledInput, &[ScheduledInput]) = scheduled.split_last().expect("events");
    let mut turned: (f32, f32) = (0.0, 0.0);

    for input in motions {
      let PlatformEventKind::MouseMoved {
        position: None,
        dx: motion_x,
        dy: motion_y,
      } = input.kind
      else {
        panic!("a turn is motions placing no pointer: {:?}", input.kind);
      };

      turned = (turned.0 + motion_x, turned.1 + motion_y);
    }

    assert_eq!(turned, (dx, dy), "the motions sum to the turn asked, over {length:?}");
    assert_eq!(motions[0].due, start, "it starts at once");
    assert!(
      motions.len() >= usize::try_from(length.as_millis() / GameInputSteps::TICK.as_millis()).expect("it fits"),
      "a motion each tick of its time: {} over {length:?}",
      motions.len()
    );

    // Each motion a tick or more after the one before, so each turns the look in a frame of its own.
    for pair in motions.windows(2) {
      assert!(
        pair[1].due - pair[0].due >= GameInputSteps::TICK,
        "{:?}",
        pair[1].due - pair[0].due
      );
    }

    assert_eq!(text.due, start + length, "what follows comes once the turn ends");
    assert_eq!(end, start + length);
  }
}

#[test]
fn refuses_a_turn_or_a_move_past_the_most_counts_or_no_number_and_a_turn_past_the_longest() {
  let mut due: Instant = Instant::now();
  let longest: u64 = u64::try_from(GameInputSteps::LONGEST.as_millis()).expect("it fits");
  let turn = |dx: f32, dy: f32, ms: Option<u64>| GameInput::Turn { dx, dy, ms };
  let jump = |dx: f32, dy: f32| GameInput::Move {
    dx,
    dy,
    x: None,
    y: None,
  };

  for input in [
    turn(GameInput::MOST_COUNTS * 2.0, 0.0, None),
    turn(0.0, f32::NEG_INFINITY, None),
    jump(f32::INFINITY, 0.0),
    jump(0.0, f32::NAN),
    jump(-1e30, 0.0),
  ] {
    let refused: String = GameInputSteps::read(vec![input.clone()], &mut due).expect_err("refused");

    assert!(refused.starts_with("a mouse count of "), "{input:?}: {refused}");
  }

  for ms in [longest + 1, u64::MAX] {
    assert_eq!(
      GameInputSteps::read(vec![turn(10.0, 0.0, Some(ms))], &mut due).err(),
      Some(String::from("the waits run past 20 s")),
      "a turn's time counts as a wait, refused before it is laid out"
    );
  }

  assert!(
    GameInputSteps::read(
      vec![turn(-GameInput::MOST_COUNTS, GameInput::MOST_COUNTS, None)],
      &mut due
    )
    .is_ok()
  );
}

#[test]
fn holds_a_pressed_key_past_a_tick_and_plays_what_follows_once_it_is_let_go() {
  let start: Instant = Instant::now();
  let (scheduled, end): (Vec<ScheduledInput>, Instant) = read_from(
    start,
    vec![
      GameInput::Press { key: String::from("W") },
      GameInput::Text {
        text: String::from("a"),
      },
    ],
  );
  let key = |is_down: bool| PlatformEventKind::Key {
    scancode: PlatformScancode::from_name("W").expect("a key SDL names"),
    is_down,
    is_repeat: false,
  };

  assert_eq!(scheduled[0].kind, key(true));
  assert_eq!(scheduled[1].kind, key(false));
  assert_eq!(scheduled[0].due, start);

  // Each may be delivered up to a main-thread frame late: two ticks apart and more, a tick still falls between them.
  assert!(scheduled[1].due - scheduled[0].due >= GameInputSteps::TICK * 2);
  assert_eq!(
    scheduled[2].due, scheduled[1].due,
    "what follows comes once it is let go"
  );
  assert_eq!(end, scheduled[1].due);
}

#[test]
fn types_a_console_line_by_presses_and_text_as_the_drawer_reads_it() {
  let view: DeveloperView = DeveloperView {
    width: 1280,
    height: 720,
    scale: 1.0,
    pixel_density: 1.0,
  };
  let (scheduled, _): (Vec<ScheduledInput>, Instant) = read_from(
    Instant::now(),
    vec![
      GameInput::Press {
        key: String::from("Grave"),
      },
      GameInput::Wait { ms: 100 },
      GameInput::Text {
        text: String::from("status"),
      },
      GameInput::Press {
        key: String::from("Return"),
      },
    ],
  );
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  // A frame for each instant the events fall due, each taken in order, then the layer built.
  for kinds in group_by_due(scheduled) {
    for kind in kinds {
      assert!(
        layer.take(
          &PlatformEvent {
            at: Duration::ZERO,
            kind
          },
          view
        ),
        "the open drawer keeps it"
      );
    }

    layer.build(DeveloperBuild::over(view));
  }

  assert!(
    layer.is_open(),
    "the console key opened the drawer once, its release toggling nothing"
  );
  assert_eq!(layer.get_console_mut().take_entered(), [String::from("status")]);
}

#[test]
fn moves_the_walking_actor_by_a_pressed_movement_key() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game_loop: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), walking_state()),
    clock,
    LoopSession::default(),
  )
  .expect("the loop starts");
  let latest = || -> LoopFrame<GameFrame> {
    let deadline: Instant = Instant::now() + WAIT;

    loop {
      if let Some(frame) = game_loop.get_feed().get_latest() {
        return (*frame).clone();
      }

      assert!(Instant::now() < deadline, "the loop never published a frame");
      std::thread::sleep(Duration::from_millis(1));
    }
  };
  // Long enough for the actor to settle on the floor before the press, and to come to rest after it.
  let settle = |ticks: u64| {
    let until: u64 = latest().tick + ticks;

    while latest().tick < until {
      std::thread::sleep(Duration::from_millis(1));
    }
  };

  settle(30);

  let before: Vec3 = latest().state.camera.position;
  let (scheduled, _): (Vec<ScheduledInput>, Instant) =
    read_from(Instant::now(), vec![GameInput::Press { key: String::from("W") }]);

  // Each event delivered as the main thread delivers it, once it falls due, to the loop as the player's layer sends it.
  for input in scheduled {
    std::thread::sleep(input.due.saturating_duration_since(Instant::now()));

    let PlatformEventKind::Key { is_down, .. } = input.kind else {
      panic!("a press is a key's down and up: {:?}", input.kind);
    };

    game_loop
      .send(GameCommand::Movement(MovementCommand::Input(MovementInput {
        at: Duration::ZERO,
        kind: MovementInputKind::Action {
          action: MovementAction::Forward,
          is_pressed: is_down,
        },
      })))
      .expect("the loop takes the command");
  }

  settle(30);

  let after: LoopFrame<GameFrame> = latest();
  let moved: f32 = after.state.camera.position.z - before.z;

  assert!(moved > 0.005, "the press walked the actor forward: {moved} m");
  assert!(moved < 0.2, "a tap, not a walk: {moved} m");
  assert!(
    after.state.velocity.length() < 1e-3,
    "and it came to rest: {}",
    after.state.velocity
  );
}

#[test]
fn turns_the_look_a_motion_a_frame_and_a_free_flight_by_the_whole_turn() {
  let viewpoint: GameViewpoint = GameViewpoint::default();
  let mut input: GamePlayerInput = GamePlayerInput::default();
  let (scheduled, _): (Vec<ScheduledInput>, Instant) = read_from(
    Instant::now(),
    vec![GameInput::Turn {
      dx: 628.0,
      dy: 40.0,
      ms: None,
    }],
  );
  let frames: Vec<Vec<PlatformEventKind>> = group_by_due(scheduled);
  // Plays every frame of the turn through the player's input, answering what each frame sent the loop.
  let play = |input: &mut GamePlayerInput| -> Vec<Vec<GamePlayerAct>> {
    let situation: GamePlayerSituation<'_> = GamePlayerSituation {
      viewpoint: &viewpoint,
      is_held: false,
      sensitivity: SENSITIVITY,
      now: Instant::now(),
    };

    frames
      .iter()
      .map(|kinds| {
        let mut acts: Vec<GamePlayerAct> = Vec::new();

        for kind in kinds {
          let event: PlatformEvent = PlatformEvent {
            at: Duration::ZERO,
            kind: kind.clone(),
          };

          input.take(&event, None, &situation, &mut acts);
        }

        input.update(&situation, &mut acts);

        acts
      })
      .collect()
  };

  // Following the actor, the look turns a little each frame and the loop is faced each frame, ending where asked.
  let sent: Vec<Vec<GamePlayerAct>> = play(&mut input);

  assert!(frames.len() > 1);
  assert!(
    sent
      .iter()
      .all(|acts| matches!(acts.as_slice(), [GamePlayerAct::Send(MovementCommand::Face(_))])),
    "{sent:?}"
  );

  let turned: f32 = viewpoint.get_look().get().yaw;

  assert!((turned - 628.0 * SENSITIVITY).abs() < 1e-4, "{turned}");

  // Flying, the same turn turns the free camera, and the loop is sent nothing.
  assert!(viewpoint.follow_free(MovementCamera::default(), Instant::now()));
  assert!(play(&mut input).iter().all(Vec::is_empty));

  let forward: Vec3 = viewpoint
    .get_free_flight()
    .expect("a flight")
    .get_camera(Instant::now())
    .get_forward();

  assert!(
    (forward.x.atan2(forward.z) - 628.0 * SENSITIVITY).abs() < 1e-4,
    "{forward}"
  );
}
