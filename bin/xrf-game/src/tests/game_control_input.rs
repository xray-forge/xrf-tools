use std::time::{Duration, Instant};

use serde_json::json;
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformScancode};
use xrf_game_wire::{GameInput, GameResponse};

use crate::tools::control::game_control_input::GameControlInput;

/// Returns the events `input` delivers at `now`.
fn feed(input: &mut GameControlInput, now: Instant) -> Vec<PlatformEventKind> {
  let mut events: Vec<PlatformEvent> = Vec::new();

  input.feed(now, Duration::ZERO, &mut events);
  events.into_iter().map(|event| event.kind).collect()
}

/// Returns the ids of the requests `input` answers now.
fn take_ids(input: &mut GameControlInput) -> Vec<String> {
  input
    .take_answered()
    .into_iter()
    .map(|response: GameResponse| response.id)
    .collect()
}

fn key(name: &str) -> PlatformScancode {
  PlatformScancode::from_name(name).expect("a key SDL names")
}

#[test]
fn answers_a_request_only_once_its_input_was_offered_and_its_last_wait_ran_out() {
  let start: Instant = Instant::now();
  let mut input: GameControlInput = GameControlInput::default();

  input
    .schedule(
      String::from("1"),
      vec![
        GameInput::Text {
          text: String::from("a"),
        },
        GameInput::Wait { ms: 100 },
      ],
      start,
    )
    .expect("scheduled");

  assert!(take_ids(&mut input).is_empty(), "nothing delivered yet");
  assert_eq!(feed(&mut input, start).len(), 1);
  assert!(take_ids(&mut input).is_empty(), "its trailing wait still runs");
  assert_eq!(
    input.get_due(),
    Some(start + Duration::from_millis(100)),
    "the main thread wakes as the wait runs out, not only for another layer"
  );

  feed(&mut input, start + Duration::from_millis(100));

  let answered: Vec<GameResponse> = input.take_answered();

  assert_eq!(answered, [GameResponse::succeed("1", json!({ "delivered": 1 }))]);
  assert_eq!(input.get_due(), None);
}

#[test]
fn starts_the_next_requests_input_where_the_last_runs_out() {
  let start: Instant = Instant::now();
  let mut input: GameControlInput = GameControlInput::default();

  input
    .schedule(String::from("1"), vec![GameInput::Wait { ms: 200 }], start)
    .expect("scheduled");
  input
    .schedule(
      String::from("2"),
      vec![GameInput::Down { key: String::from("W") }],
      start + Duration::from_millis(50),
    )
    .expect("scheduled");

  assert!(feed(&mut input, start + Duration::from_millis(199)).is_empty());
  assert_eq!(feed(&mut input, start + Duration::from_millis(200)).len(), 1);
  assert_eq!(take_ids(&mut input), ["1", "2"], "in the order they came");
}

#[test]
fn lets_go_of_what_its_input_holds_and_forgets_the_rest_as_a_bridge_leaves() {
  let start: Instant = Instant::now();
  let mut input: GameControlInput = GameControlInput::default();

  input
    .schedule(
      String::from("1"),
      vec![
        GameInput::Down { key: String::from("W") },
        GameInput::MouseDown {
          x: 5.0,
          y: 6.0,
          button: None,
        },
        GameInput::Wait { ms: 10_000 },
        GameInput::Up { key: String::from("W") },
      ],
      start,
    )
    .expect("scheduled");
  feed(&mut input, start);

  assert!(input.is_key_held(key("W")));

  let left: Instant = start + Duration::from_millis(10);

  input.leave(left);

  assert_eq!(
    feed(&mut input, left),
    [
      PlatformEventKind::Key {
        scancode: key("W"),
        is_down: false,
        is_repeat: false,
      },
      PlatformEventKind::MouseButton {
        button: PlatformMouseButton::Left,
        is_down: false,
        x: 5.0,
        y: 6.0,
      },
    ]
  );
  assert!(!input.is_key_held(key("W")));
  assert!(
    feed(&mut input, start + Duration::from_secs(20)).is_empty(),
    "its scheduled input is gone"
  );
  assert!(
    take_ids(&mut input).is_empty() && input.take_unanswered().is_empty(),
    "nobody hears its answer"
  );

  // The next bridge's input starts now, not after the left bridge's wait.
  input
    .schedule(
      String::from("a-1"),
      vec![GameInput::Press { key: String::from("A") }],
      left,
    )
    .expect("scheduled");

  assert_eq!(feed(&mut input, left).len(), 1);
}

#[test]
fn lets_go_of_nothing_as_a_bridge_holding_nothing_leaves() {
  let start: Instant = Instant::now();
  let mut input: GameControlInput = GameControlInput::default();

  input
    .schedule(
      String::from("1"),
      vec![GameInput::Press { key: String::from("W") }],
      start,
    )
    .expect("scheduled");
  feed(&mut input, start + Duration::from_secs(1));
  input.leave(start + Duration::from_secs(2));

  assert!(
    feed(&mut input, start + Duration::from_secs(2)).is_empty(),
    "a press let go already: no release fed, so the actor is sent none"
  );
}

#[test]
fn hands_every_unanswered_request_back_once_as_play_ends() {
  let start: Instant = Instant::now();
  let mut input: GameControlInput = GameControlInput::default();

  input
    .schedule(String::from("1"), vec![GameInput::Wait { ms: 500 }], start)
    .expect("scheduled");

  assert_eq!(input.take_unanswered(), ["1"]);
  assert!(input.take_unanswered().is_empty());
}
