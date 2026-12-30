use std::time::{Duration, Instant};

use xrf_game_contract::{MovementAction, MovementInputKind, MovementInputState, WeaponCommand};
use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::{LoopFrame, LoopPace, LoopSnapshots};
use xrf_game_movement::{MovementCamera, MovementInput};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformScancode};
use xrf_game_server::GameFlowStage;
use xrf_game_settings::GameInputSettings;
use xrf_game_state::fixtures::fixture_states::{drawn_rifle, latest_frame};
use xrf_game_state::{GameControl, GameFrame, GameHandFrame, GamePauseReason};
use xrf_math::glam::Vec3;

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bindings::GameBindings;
use crate::input::game_controls::GameControls;
use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_input::GamePlayerInput;
use crate::layer::game_player_situation::GamePlayerSituation;
use crate::layer::game_player_taken::GamePlayerTaken;
use crate::tests::fixtures::{aimed_rifle, create_actions};
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_free_flight::GameFreeFlight;

const SENSITIVITY: f32 = 0.0025;

/// Player input with Call of Pripyat bindings and a loop whose latest frame is `taken`. Sent commands count as taken
/// unless `is_refused`.
struct Player {
  input: GamePlayerInput,
  bindings: GameBindings,
  camera_manager: GameCameraManager,
  is_held: bool,
  is_replaying: bool,
  is_refused: bool,
  taken: GamePlayerTaken,
  now: Instant,
}

impl Player {
  fn new() -> Self {
    Self {
      input: GamePlayerInput::default(),
      bindings: GameBindings::new(
        &GameControls::default(),
        &create_actions(&[("wpn_3", &["primary"])]),
        &GameInputSettings::default(),
      ),
      camera_manager: GameCameraManager::default(),
      is_held: false,
      is_replaying: false,
      is_refused: false,
      taken: GamePlayerTaken::default(),
      now: Instant::now(),
    }
  }

  fn act<T>(
    &mut self,
    body: impl FnOnce(&mut GamePlayerInput, &GamePlayerSituation<'_>, &mut Vec<GamePlayerAct>) -> T,
  ) -> (T, Vec<GamePlayerAct>) {
    let situation: GamePlayerSituation<'_> = GamePlayerSituation {
      camera_manager: &self.camera_manager,
      is_held: self.is_held,
      is_replaying: self.is_replaying,
      taken: Some(self.taken),
      sensitivity: SENSITIVITY,
      now: self.now,
    };
    let mut acts: Vec<GamePlayerAct> = Vec::new();
    let answer: T = body(&mut self.input, &situation, &mut acts);

    for act in &acts {
      if let GamePlayerAct::Control(control) = act
        && !self.is_refused
      {
        self.input.note_sent(control, self.taken.tick);
      }
    }

    (answer, acts)
  }

  fn step(&mut self, ticks: u64, held: MovementInputState) {
    self.taken = GamePlayerTaken {
      tick: self.taken.tick + ticks,
      held,
      ..self.taken
    };
  }

  fn restore(&mut self, taken: GamePlayerTaken) {
    self.taken = GamePlayerTaken {
      restores: self.taken.restores + 1,
      ..taken
    };
  }

  fn take(&mut self, kind: PlatformEventKind) -> (GameInputReply, Vec<GamePlayerAct>) {
    let event: PlatformEvent = PlatformEvent {
      at: Duration::from_secs(1),
      kind,
    };
    let press: Option<GameBindingPress> = self.bindings.read(&event);

    self.act(|input, situation, acts| input.take(&event, press, situation, acts))
  }

  fn update(&mut self) -> Vec<GamePlayerAct> {
    self.act(|input, situation, acts| input.update(situation, acts)).1
  }

  fn fly(&self) {
    assert!(self.camera_manager.follow_free(MovementCamera::default(), self.now));
  }
}

fn key(name: &str, is_down: bool) -> PlatformEventKind {
  PlatformEventKind::Key {
    scancode: PlatformScancode::from_name(name).expect("a key SDL names"),
    is_down,
    is_repeat: false,
  }
}

#[test]
fn the_wheel_zooms_only_while_the_sights_are_held() {
  let mut player: Player = Player::new();
  let wheel = |dy: f32| PlatformEventKind::MouseWheel { dx: 0.0, dy };
  let sights = |is_down: bool| PlatformEventKind::MouseButton {
    button: PlatformMouseButton::Right,
    is_down,
    x: 0.0,
    y: 0.0,
  };
  let zoom = |is_in: bool| {
    vec![GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::Zoom {
      is_in,
    }))]
  };

  assert_eq!(player.take(wheel(1.0)).1, []);
  player.take(sights(true));
  assert_eq!(player.take(wheel(1.0)), (GameInputReply::Handled, zoom(true)));
  assert_eq!(player.take(wheel(-1.0)).1, zoom(false));
  assert_eq!(player.take(wheel(2.0)).1, [zoom(true), zoom(true)].concat());
  assert_eq!(
    [0.25, 0.25, 0.25, 0.25, 0.5].map(|dy| player.take(wheel(dy)).1.len()),
    [0, 0, 0, 1, 0],
    "a smooth wheel adds up to a notch"
  );
  assert_eq!(player.take(wheel(-0.75)).1, [], "turned back, it starts anew");
  player.take(sights(false));
  assert_eq!(player.take(wheel(-1.0)).1, []);
}

#[test]
fn the_mouse_turns_the_look_as_many_times_slower_as_a_sight_magnifies() {
  let turn = |hand: GameHandFrame| -> f32 {
    let mut player: Player = Player::new();
    let snapshots: LoopSnapshots<GameFrame> = LoopSnapshots::default();
    let mut frame: LoopFrame<GameFrame> = latest_frame(1);

    frame.state.hand = Some(hand);
    snapshots.publish(player.now, frame);
    player
      .camera_manager
      .get_drawn_camera(&snapshots.read(player.now).expect("a frame"), player.now, &mut None);

    player.take(mouse(100.0, 0.0));
    player
      .camera_manager
      .get_control_rotation()
      .take_changed()
      .expect("turned")
      .yaw
  };
  let (plain, magnified): (f32, f32) = (turn(drawn_rifle()), turn(aimed_rifle(4.0, 0.0)));

  assert!(plain != 0.0);
  assert!((magnified * 4.0 - plain).abs() < 1e-5, "{magnified} to {plain}");
}

fn mouse(dx: f32, dy: f32) -> PlatformEventKind {
  PlatformEventKind::MouseMoved { position: None, dx, dy }
}

fn release() -> GamePlayerAct {
  release_at(Duration::from_secs(1))
}

fn release_at(at: Duration) -> GamePlayerAct {
  GamePlayerAct::Control(GameControl::Input(MovementInput {
    at,
    kind: MovementInputKind::ReleaseAll,
  }))
}

fn released_trigger() -> GamePlayerAct {
  GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::Fire { is_down: false }))
}

fn released_sights() -> GamePlayerAct {
  GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::Aim { is_down: false }))
}

#[test]
fn sends_the_loop_nothing_while_flying_from_standing() {
  let mut player: Player = Player::new();

  assert!(player.update().is_empty());
  player.fly();

  // The flight starts while the player stands and takes every key.
  assert!(player.update().is_empty());

  for kind in [
    key("W", true),
    mouse(40.0, 0.0),
    PlatformEventKind::MouseWheel { dx: 0.0, dy: 1.0 },
  ] {
    let (reply, acts): (GameInputReply, Vec<GamePlayerAct>) = player.take(kind);

    assert_eq!(reply, GameInputReply::Handled);
    assert!(acts.is_empty(), "{acts:?}");
  }

  assert!(player.update().is_empty());

  let flight: GameFreeFlight = player.camera_manager.get_free_flight().expect("a flight");

  assert!(flight.get_held().is_held(MovementAction::Forward));
  assert_eq!(flight.get_speed(), 20.0, "a notch up doubles it");
}

#[test]
fn a_release_lets_go_of_the_keys_the_actor_holds_and_sends_nothing_while_it_stands() {
  let mut player: Player = Player::new();
  let release_at = |player: &mut Player| {
    player
      .act(|input, situation, acts| input.release(Duration::from_secs(1), situation, acts))
      .1
  };

  assert!(release_at(&mut player).is_empty(), "standing, nothing to let go");

  player.take(key("W", true));

  assert_eq!(
    release_at(&mut player),
    [release()],
    "the held key let go, as the window's input goes off"
  );
  assert!(release_at(&mut player).is_empty(), "let go once");
}

#[test]
fn a_hold_begun_while_the_actor_stands_sends_nothing_and_one_begun_walking_lets_go_once() {
  let mut player: Player = Player::new();

  player.is_held = true;
  assert!(player.update().is_empty(), "standing, nothing to let go");
  player.is_held = false;
  assert!(player.update().is_empty());

  player.take(key("W", true));
  player.is_held = true;
  assert_eq!(player.update(), [release()], "walking, let go as the hold begins");
  assert!(player.update().is_empty(), "once");
}

#[test]
fn a_lost_focus_lets_go_only_where_the_actor_holds_a_key() {
  let mut player: Player = Player::new();

  assert!(
    player
      .take(PlatformEventKind::Focused { is_focused: false })
      .1
      .is_empty(),
    "standing, nothing to let go"
  );

  player.take(key("W", true));

  assert_eq!(
    player.take(PlatformEventKind::Focused { is_focused: false }).1,
    [release()]
  );
  assert!(
    player
      .take(PlatformEventKind::Focused { is_focused: false })
      .1
      .is_empty(),
    "once"
  );
}

fn walking() -> MovementInputState {
  let mut held: MovementInputState = MovementInputState::default();

  held.apply(MovementInputKind::Action {
    action: MovementAction::Forward,
    is_pressed: true,
  });
  held
}

#[test]
fn lets_go_keys_a_replay_left_down_as_it_ends_and_none_where_it_left_none() {
  let mut player: Player = Player::new();

  player.is_replaying = true;
  assert!(player.update().is_empty());
  player.step(50, walking());
  player.is_replaying = false;
  // No event came before, so the release is stamped zero.
  assert_eq!(
    player.update(),
    [release_at(Duration::ZERO)],
    "the replay's keys let go at its end"
  );

  player.is_replaying = true;
  player.update();
  player.step(50, MovementInputState::default());
  player.is_replaying = false;
  assert!(player.update().is_empty(), "standing at its end, nothing to let go");
}

#[test]
fn reads_what_the_loop_took_so_a_refused_press_holds_nothing_and_keys_held_elsewhere_count() {
  let mut player: Player = Player::new();

  player.is_refused = true;
  player.take(key("W", true));
  player.is_refused = false;
  player.step(5, MovementInputState::default());
  player.is_held = true;
  assert!(player.update().is_empty(), "a refused press changed nothing");

  // A seize also releases keys only the loop holds, as after a replay.
  player.is_held = false;
  player.update();
  player.step(5, walking());

  let ((), released): ((), Vec<GamePlayerAct>) =
    player.act(|input, situation, acts| input.release(Duration::from_secs(1), situation, acts));

  assert_eq!(released, [release()]);
}

#[test]
fn sends_a_release_once_while_paused_though_the_loop_has_not_taken_it_yet() {
  let mut player: Player = Player::new();

  player.take(key("W", true));
  player.step(5, walking());
  player.is_held = true;
  assert_eq!(player.update(), [release()]);

  // The loop stands still, so its frame still shows walking. The sent release must not be repeated.
  let ((), seized): ((), Vec<GamePlayerAct>) =
    player.act(|input, situation, acts| input.release(Duration::from_secs(1), situation, acts));

  assert!(seized.is_empty(), "{seized:?}");
  assert!(
    player
      .take(PlatformEventKind::Focused { is_focused: false })
      .1
      .is_empty()
  );
}

#[test]
fn releases_the_keys_held_as_the_flight_begins_and_nothing_after() {
  let mut player: Player = Player::new();
  let (_, pressed): (GameInputReply, Vec<GamePlayerAct>) = player.take(key("W", true));

  assert_eq!(
    pressed,
    [GamePlayerAct::Control(GameControl::Input(MovementInput {
      at: Duration::from_secs(1),
      kind: MovementInputKind::Action {
        action: MovementAction::Forward,
        is_pressed: true,
      },
    }))]
  );
  assert!(player.update().is_empty());

  player.fly();

  assert_eq!(player.update(), [release()]);
  assert!(player.update().is_empty());
  assert!(player.take(key("W", false)).1.is_empty());
  assert!(player.update().is_empty());
}

#[test]
fn turns_the_free_camera_not_the_look_while_flying() {
  let mut player: Player = Player::new();

  player.take(mouse(100.0, 0.0));

  let turned: Vec<GamePlayerAct> = player.update();

  assert!(
    matches!(turned.as_slice(), [GamePlayerAct::Control(GameControl::Face(_))]),
    "the actor faces the control rotation once it turned: {turned:?}"
  );

  player.fly();
  player.take(mouse(100.0, 0.0));

  assert!(player.update().is_empty(), "no Face while flying");
  assert_eq!(player.camera_manager.get_control_rotation().take_changed(), None);

  let forward: Vec3 = player
    .camera_manager
    .get_free_flight()
    .expect("a flight")
    .get_camera(player.now)
    .get_forward();

  assert!((forward.x - (100.0 * SENSITIVITY).sin()).abs() < 1e-5, "{forward}");
}

#[test]
fn flies_while_the_loop_is_held_and_lets_its_keys_go_when_a_layer_seizes_them() {
  let mut player: Player = Player::new();

  player.is_held = true;
  player.update();
  player.fly();

  let (reply, acts): (GameInputReply, Vec<GamePlayerAct>) = player.take(key("Space", true));

  assert_eq!(reply, GameInputReply::Handled);
  assert!(acts.is_empty());
  assert!(player.update().is_empty(), "the hold's own release is not the flight's");

  let held = |player: &Player| {
    player
      .camera_manager
      .get_free_flight()
      .expect("a flight")
      .get_held()
      .is_held(MovementAction::Up)
  };

  assert!(held(&player));

  let ((), acts): ((), Vec<GamePlayerAct>) =
    player.act(|input, situation, acts| input.release(Duration::from_secs(2), situation, acts));

  assert!(acts.is_empty(), "a seize while flying sends the loop nothing");
  assert!(!held(&player));
}

#[test]
fn leaves_the_flight_on_escape_through_the_console_and_passes_escape_otherwise() {
  let mut player: Player = Player::new();

  // Escape is left to play here, which opens the pause menu.
  assert_eq!(
    player.take(key("Escape", true)),
    (GameInputReply::Unhandled, Vec::new())
  );

  player.fly();

  assert_eq!(
    player.take(key("Escape", true)),
    (
      GameInputReply::Handled,
      vec![GamePlayerAct::RunConsole(String::from("camera free off"))]
    )
  );
  assert_eq!(player.take(key("Escape", false)).0, GameInputReply::Unhandled);
}

#[test]
fn switches_noclip_through_the_console_line_its_command_holds() {
  let mut player: Player = Player::new();

  assert_eq!(
    player.take(key("N", true)),
    (
      GameInputReply::Handled,
      vec![GamePlayerAct::RunConsole(String::from("noclip"))]
    )
  );

  player.is_held = true;

  assert_eq!(player.take(key("N", true)), (GameInputReply::Handled, Vec::new()));

  player.is_held = false;
  player.fly();

  assert_eq!(player.take(key("N", true)), (GameInputReply::Handled, Vec::new()));
}

fn trigger(is_down: bool) -> PlatformEventKind {
  button(PlatformMouseButton::Left, is_down)
}

fn sights(is_down: bool) -> PlatformEventKind {
  button(PlatformMouseButton::Right, is_down)
}

fn button(button: PlatformMouseButton, is_down: bool) -> PlatformEventKind {
  PlatformEventKind::MouseButton {
    button,
    is_down,
    x: 0.0,
    y: 0.0,
  }
}

fn weapon(command: WeaponCommand) -> GamePlayerAct {
  GamePlayerAct::Control(GameControl::Weapon(command))
}

#[test]
fn a_hold_lets_go_of_the_trigger_until_it_is_pressed_again() {
  for is_let_go_held in [true, false] {
    let mut player: Player = Player::new();

    assert_eq!(
      player.take(trigger(true)).1,
      [weapon(WeaponCommand::Fire { is_down: true })]
    );
    player.is_held = true;
    assert_eq!(player.update(), [weapon(WeaponCommand::Fire { is_down: false })]);
    assert!(player.update().is_empty(), "once");

    if is_let_go_held {
      assert!(player.take(trigger(false)).1.is_empty());
    }

    player.is_held = false;
    assert!(player.update().is_empty(), "nothing waits for the loop to run");

    if !is_let_go_held {
      assert!(player.take(trigger(false)).1.is_empty(), "let go already");
    }

    assert_eq!(
      player.take(trigger(true)).1,
      [weapon(WeaponCommand::Fire { is_down: true })]
    );
    assert_eq!(
      player.take(trigger(false)).1,
      [weapon(WeaponCommand::Fire { is_down: false })]
    );
  }
}

/// No frame is drawn between the hold's start and end.
#[test]
fn a_release_under_a_hold_no_frame_saw_lets_go_of_the_trigger() {
  let mut player: Player = Player::new();

  player.take(trigger(true));
  player.is_held = true;
  assert_eq!(
    player.take(trigger(false)).1,
    [weapon(WeaponCommand::Fire { is_down: false })]
  );
  player.is_held = false;
  assert!(player.update().is_empty());
}

#[test]
fn a_hold_drops_every_key_of_the_players_and_their_releases_after_it() {
  let mut player: Player = Player::new();

  player.is_held = true;
  player.update();

  for kind in [
    key("W", true),
    key("F", true),
    key("G", true),
    key("3", true),
    key("F1", true),
    key("I", true),
    key("R", true),
    key("0", true),
    trigger(true),
    sights(true),
  ] {
    assert_eq!(
      player.take(kind.clone()),
      (GameInputReply::Handled, Vec::new()),
      "{kind:?}"
    );
  }

  assert_eq!(player.take(key("F5", true)), (GameInputReply::Unhandled, Vec::new()));

  player.is_held = false;
  assert!(player.update().is_empty());
  assert!(player.take(trigger(false)).1.is_empty());
  assert!(player.take(sights(false)).1.is_empty());
}

#[test]
fn the_players_keys_ask_the_loop_and_the_inventory_key_its_window_while_it_runs() {
  let mut player: Player = Player::new();
  let inventory = |command: InventoryCommand| GamePlayerAct::Control(GameControl::Inventory(command));

  for (name, act) in [
    ("F", GamePlayerAct::Control(GameControl::Use)),
    ("G", inventory(InventoryCommand::DropActive)),
    (
      "3",
      inventory(InventoryCommand::Activate {
        slots: vec![String::from("primary")],
      }),
    ),
    ("F1", inventory(InventoryCommand::UseQuick { slot: 1 })),
    ("R", weapon(WeaponCommand::Reload)),
    ("I", GamePlayerAct::OpenInventory),
  ] {
    assert_eq!(
      player.take(key(name, true)),
      (GameInputReply::Handled, vec![act]),
      "{name}"
    );
  }
}

#[test]
fn a_focus_lost_lets_go_of_the_sights_once_and_under_a_hold_sends_nothing_more() {
  let mut player: Player = Player::new();
  let lost = PlatformEventKind::Focused { is_focused: false };
  let lowered = || weapon(WeaponCommand::Aim { is_down: false });

  player.take(sights(true));
  assert_eq!(player.take(lost.clone()).1, [lowered()]);
  assert!(player.take(lost.clone()).1.is_empty(), "once");

  player.take(sights(true));
  player.is_held = true;
  assert_eq!(player.update(), [lowered()]);
  assert!(player.take(lost).1.is_empty(), "let go as the hold began");
  player.is_held = false;
  assert!(player.update().is_empty());
}

#[test]
fn a_step_is_a_hold_to_the_keys_and_lets_go_of_nothing_twice() {
  let mut player: Player = Player::new();

  player.take(trigger(true));
  player.is_held = true;
  assert_eq!(player.update().len(), 1);

  for _ in 0..3 {
    player.step(1, MovementInputState::default());
    assert!(player.take(trigger(false)).1.is_empty());
    assert!(player.take(trigger(true)).1.is_empty());
    assert!(player.update().is_empty());
  }
}

#[test]
fn holds_the_player_under_a_load_or_a_pause_and_not_in_play() {
  let paused: LoopPace = LoopPace::Paused {
    tick: 7,
    holds: vec![GamePauseReason::MENU],
  };

  for (stage, pace, is_held) in [
    (GameFlowStage::Menu, None, false),
    (GameFlowStage::Loading, None, true),
    (GameFlowStage::Loading, Some(&LoopPace::Running), true),
    (GameFlowStage::Loading, Some(&paused), true),
    (GameFlowStage::Playing, Some(&LoopPace::Running), false),
    (GameFlowStage::Playing, Some(&paused), true),
  ] {
    assert_eq!(
      GamePlayerSituation::is_player_held(stage, pace),
      is_held,
      "{stage:?}, {pace:?}"
    );
  }
}

#[test]
fn a_hold_under_a_flight_drops_the_players_keys_and_flies_on() {
  let mut player: Player = Player::new();

  player.take(trigger(true));
  player.fly();
  assert!(player.update().is_empty(), "the flight takes the movement keys alone");
  player.is_held = true;
  assert_eq!(player.update(), [weapon(WeaponCommand::Fire { is_down: false })]);

  assert!(player.take(trigger(true)).1.is_empty());
  assert!(player.take(key("F", true)).1.is_empty());
  assert!(player.take(key("W", true)).1.is_empty());
  assert!(
    player
      .camera_manager
      .get_free_flight()
      .expect("a flight")
      .get_held()
      .is_held(MovementAction::Forward)
  );
}

#[test]
fn a_trigger_the_loop_refused_is_not_held() {
  let mut player: Player = Player::new();

  player.is_refused = true;
  player.take(trigger(true));
  player.is_refused = false;
  assert!(player.take(trigger(false)).1.is_empty());
}

/// The save holds the walk keys, the trigger and the sights down, which nobody presses after the restore.
#[test]
fn lets_go_once_of_what_a_load_put_in_place_holds() {
  let mut player: Player = Player::new();

  player.update();
  player.step(500, MovementInputState::default());
  player.restore(GamePlayerTaken {
    tick: 20,
    held: walking(),
    is_trigger_held: true,
    is_sights_held: true,
    ..GamePlayerTaken::default()
  });

  assert_eq!(
    player.update(),
    [release_at(Duration::ZERO), released_trigger(), released_sights()]
  );
  assert!(player.update().is_empty(), "once");
}

#[test]
fn a_load_of_an_earlier_tick_forgets_the_keys_sent_before_it() {
  let mut player: Player = Player::new();

  player.step(500, MovementInputState::default());
  player.take(key("W", true));
  player.restore(GamePlayerTaken {
    tick: 20,
    ..GamePlayerTaken::default()
  });

  assert!(player.update().is_empty(), "the state loaded stands");

  player.is_held = true;
  assert!(player.update().is_empty(), "and holds no key to let go");
}

#[test]
fn leaves_a_replay_the_keys_a_load_in_it_holds_until_it_ends() {
  let mut player: Player = Player::new();

  player.is_replaying = true;
  player.update();
  player.restore(GamePlayerTaken {
    tick: 20,
    held: walking(),
    ..GamePlayerTaken::default()
  });
  assert!(player.update().is_empty(), "the replay's own");

  player.is_replaying = false;
  assert_eq!(player.update(), [release_at(Duration::ZERO)]);
}

#[test]
fn lets_go_a_trigger_and_sights_a_replay_left_held_as_it_ends() {
  let mut player: Player = Player::new();

  player.is_replaying = true;
  player.update();
  player.taken.is_trigger_held = true;
  player.taken.is_sights_held = true;
  assert!(player.update().is_empty(), "the replay's own");

  player.is_replaying = false;
  assert_eq!(player.update(), [released_trigger(), released_sights()]);
  assert!(player.update().is_empty(), "once");
}

/// The restored frame does not show the press yet, which must still be released.
#[test]
fn lets_go_a_trigger_pressed_before_the_loaded_frame_is_seen() {
  let mut player: Player = Player::new();

  player.update();
  player.act(|_, _, acts| {
    acts.push(GamePlayerAct::Control(GameControl::Weapon(WeaponCommand::Fire {
      is_down: true,
    })));
  });
  player.restore(GamePlayerTaken::default());

  assert_eq!(player.update(), [released_trigger()]);
}
