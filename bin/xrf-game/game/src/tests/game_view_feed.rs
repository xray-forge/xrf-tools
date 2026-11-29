use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopRead, LoopSession, LoopStepper};
use xrf_game_movement::{MovementAction, MovementCamera, MovementCommand, MovementInput, MovementInputKind};
use xrf_world::{WorldFedCamera, WorldFedClock};

use crate::input::game_look::GameLook;
use crate::state::game_command::GameCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_state::GameState;
use crate::state::game_view_feed::GameViewFeed;
use crate::tests::fixtures::state;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// How far past the latest tick the view is read: inside the furthest it is carried.
const AHEAD: Duration = Duration::from_millis(40);

/// What the feed reads now, there being a frame.
fn read(game_loop: &GameLoop<GameState>) -> LoopRead<GameFrame> {
  game_loop.get_feed().read(Instant::now()).expect("a frame")
}

#[test]
fn holds_the_view_and_the_days_rate_still_while_paused() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game_loop: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), state()),
    clock,
    LoopSession::default(),
  )
  .expect("the loop starts");
  let feed: GameViewFeed = GameViewFeed::new(
    Arc::clone(game_loop.get_feed()),
    Arc::new(GameLook::default()),
    WorldFedCamera::default(),
  );

  game_loop
    .send(GameCommand::Movement(MovementCommand::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action {
        action: MovementAction::Forward,
        is_pressed: true,
      },
    })))
    .expect("the loop takes the command");

  let deadline: Instant = Instant::now() + WAIT;

  while game_loop
    .get_feed()
    .get_latest()
    .is_none_or(|frame: Arc<LoopFrame<GameFrame>>| frame.state.velocity.length() == 0.0)
  {
    assert!(Instant::now() < deadline, "the player never moved");
    std::thread::sleep(Duration::from_millis(1));
  }

  // Running, the view is carried past the tick the way the player moves, and the day runs at its factor.
  let running: LoopRead<GameFrame> = read(&game_loop);
  let carried: MovementCamera = feed.get_camera(&running, running.latest_at + AHEAD);

  assert_ne!(carried.position, running.latest.state.camera.position);
  assert_eq!(feed.get_clock(&running).rate, running.latest.state.time_factor);

  game_loop
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause");

  // Paused, the view stands where the latest tick left it however far past it, and the day holds there.
  let paused: LoopRead<GameFrame> = read(&game_loop);

  assert_eq!(
    feed.get_camera(&paused, paused.latest_at + AHEAD).position,
    paused.latest.state.camera.position
  );
  assert_eq!(
    feed.get_clock(&paused),
    WorldFedClock {
      time: paused.latest.state.time_of_day,
      rate: 0.0,
    }
  );
}
