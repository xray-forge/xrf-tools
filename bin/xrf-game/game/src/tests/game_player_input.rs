use std::time::{Duration, Instant};

use xrf_game_movement::{MovementAction, MovementCamera, MovementCommand, MovementInput, MovementInputKind};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_math::glam::Vec3;

use crate::input::game_bindings::GameBindings;
use crate::layer::game_input_fate::GameInputFate;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_input::GamePlayerInput;
use crate::layer::game_player_situation::GamePlayerSituation;
use crate::view::game_free_flight::GameFreeFlight;
use crate::view::game_viewpoint::GameViewpoint;

/// The input settings' radians a mouse count.
const SENSITIVITY: f32 = 0.0025;

/// The player's input with Call of Pripyat's bindings, offered events as the player's layer offers them.
struct Player {
  input: GamePlayerInput,
  bindings: GameBindings,
  viewpoint: GameViewpoint,
  is_held: bool,
  now: Instant,
}

impl Player {
  fn new() -> Self {
    Self {
      input: GamePlayerInput::default(),
      bindings: GameBindings::default(),
      viewpoint: GameViewpoint::default(),
      is_held: false,
      now: Instant::now(),
    }
  }

  /// Runs `body` on the input in the player's situation now, answering what it answers and what it asked of play.
  fn act<T>(
    &mut self,
    body: impl FnOnce(&mut GamePlayerInput, &GamePlayerSituation<'_>, &mut Vec<GamePlayerAct>) -> T,
  ) -> (T, Vec<GamePlayerAct>) {
    let situation: GamePlayerSituation<'_> = GamePlayerSituation {
      viewpoint: &self.viewpoint,
      is_held: self.is_held,
      sensitivity: SENSITIVITY,
      now: self.now,
    };
    let mut acts: Vec<GamePlayerAct> = Vec::new();
    let answer: T = body(&mut self.input, &situation, &mut acts);

    (answer, acts)
  }

  /// Offers `kind` at 1 s on the platform's clock, answering its fate and what it asked of play.
  fn take(&mut self, kind: PlatformEventKind) -> (GameInputFate, Vec<GamePlayerAct>) {
    let event: PlatformEvent = PlatformEvent {
      at: Duration::from_secs(1),
      kind,
    };
    let command: Option<MovementCommand> = self.bindings.read(&event);

    self.act(|input, situation, acts| input.take(&event, command, situation, acts))
  }

  /// Moves the input on a frame, answering what it asked of play.
  fn update(&mut self) -> Vec<GamePlayerAct> {
    self.act(|input, situation, acts| input.update(situation, acts)).1
  }

  /// Starts a free camera at the origin facing `+z`.
  fn fly(&self) {
    assert!(self.viewpoint.follow_free(MovementCamera::default(), self.now));
  }
}

fn key(name: &str, is_down: bool) -> PlatformEventKind {
  PlatformEventKind::Key {
    scancode: PlatformScancode::from_name(name).expect("a key SDL names"),
    is_down,
    is_repeat: false,
  }
}

fn mouse(dx: f32, dy: f32) -> PlatformEventKind {
  PlatformEventKind::MouseMoved { position: None, dx, dy }
}

fn release() -> GamePlayerAct {
  GamePlayerAct::Send(MovementCommand::Input(MovementInput {
    at: Duration::from_secs(1),
    kind: MovementInputKind::ReleaseAll,
  }))
}

#[test]
fn sends_the_loop_nothing_while_flying_from_standing() {
  let mut player: Player = Player::new();

  assert!(player.update().is_empty());
  player.fly();

  // Entered standing, then flown by every way in: nothing reaches the loop, the flight takes each.
  assert!(player.update().is_empty());

  for kind in [
    key("W", true),
    mouse(40.0, 0.0),
    PlatformEventKind::MouseWheel { dx: 0.0, dy: 1.0 },
  ] {
    let (fate, acts): (GameInputFate, Vec<GamePlayerAct>) = player.take(kind);

    assert_eq!(fate, GameInputFate::Kept);
    assert!(acts.is_empty(), "{acts:?}");
  }

  assert!(player.update().is_empty());

  let flight: GameFreeFlight = player.viewpoint.get_free_flight().expect("a flight");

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
fn releases_the_keys_held_as_the_flight_begins_and_nothing_after() {
  let mut player: Player = Player::new();
  let (_, pressed): (GameInputFate, Vec<GamePlayerAct>) = player.take(key("W", true));

  assert_eq!(
    pressed,
    [GamePlayerAct::Send(MovementCommand::Input(MovementInput {
      at: Duration::from_secs(1),
      kind: MovementInputKind::Action {
        action: MovementAction::Forward,
        is_pressed: true,
      },
    }))]
  );
  assert!(player.update().is_empty());

  player.fly();

  // As the console's opening lets them go, once; the key's release then goes to the flight.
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
    matches!(turned.as_slice(), [GamePlayerAct::Send(MovementCommand::Face(_))]),
    "the actor faces the look once it turned: {turned:?}"
  );

  player.fly();
  player.take(mouse(100.0, 0.0));

  assert!(player.update().is_empty(), "no Face while flying");
  assert_eq!(player.viewpoint.get_look().take_changed(), None);

  let forward: Vec3 = player
    .viewpoint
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

  let (fate, acts): (GameInputFate, Vec<GamePlayerAct>) = player.take(key("Space", true));

  assert_eq!(fate, GameInputFate::Kept);
  assert!(acts.is_empty());
  assert!(player.update().is_empty(), "the hold's own release is not the flight's");

  let held = |player: &Player| {
    player
      .viewpoint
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

  // Following the actor, Escape is no layer's here: play's fallthrough pauses on it.
  assert_eq!(player.take(key("Escape", true)), (GameInputFate::Passed, Vec::new()));

  player.fly();

  assert_eq!(
    player.take(key("Escape", true)),
    (GameInputFate::Kept, vec![GamePlayerAct::RunConsole("free_camera off")])
  );
  assert_eq!(player.take(key("Escape", false)).0, GameInputFate::Passed);
}
