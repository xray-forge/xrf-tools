use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_loop::{GameLoop, LoopClock, LoopFeed, LoopFrame, LoopRead, LoopSession, LoopStepper};
use xrf_game_movement::{
  MovementAction, MovementCamera, MovementCommand, MovementHeading, MovementInput, MovementInputKind,
};
use xrf_math::glam::Vec3;
use xrf_world::{WorldFedCamera, WorldFedClock};

use crate::state::game_command::GameCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_state::GameState;
use crate::state::game_view_feed::GameViewFeed;
use crate::tests::fixtures::state;
use crate::view::game_viewpoint::GameViewpoint;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// How far past the latest tick the view is read: inside the furthest it is carried.
const AHEAD: Duration = Duration::from_millis(40);

/// What the feed reads now, there being a frame.
fn read(game_loop: &GameLoop<GameState>) -> LoopRead<GameFrame> {
  game_loop.get_feed().read(Instant::now()).expect("a frame")
}

fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-3), "{actual} is not {expected}");
}

/// A feed holding one tick of a game whose player stands at `camera`, published at `at`.
fn publish_standing(camera: MovementCamera, at: Instant) -> Arc<LoopFeed<GameFrame>> {
  let feed: Arc<LoopFeed<GameFrame>> = Arc::new(LoopFeed::default());
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state());

  stepper
    .step([GameCommand::Movement(MovementCommand::SetCamera(camera))])
    .expect("a step");
  feed.publish(at, stepper.get_frame());

  feed
}

/// A key bound to `action` pressed or let go.
fn press(action: MovementAction, is_pressed: bool) -> MovementInputKind {
  MovementInputKind::Action { action, is_pressed }
}

#[test]
fn starts_the_flight_where_the_actor_view_stands_and_flies_it_apart_from_the_actor() {
  let at: Instant = Instant::now();
  let actor: MovementCamera = MovementCamera::looking_at(Vec3::new(4.0, 5.0, 6.0), Vec3::new(4.0, 5.0, 7.0));
  let feed: Arc<LoopFeed<GameFrame>> = publish_standing(actor, at);
  let viewpoint: Arc<GameViewpoint> = Arc::new(GameViewpoint::default());
  let view: GameViewFeed = GameViewFeed::new(Arc::clone(&feed), Arc::clone(&viewpoint), WorldFedCamera::default());
  let read: LoopRead<GameFrame> = feed.read(at).expect("a frame");
  let before: MovementCamera = view.get_camera(&read, at);

  assert!(viewpoint.follow_free(viewpoint.get_actor_camera(&feed, &read, at), at));

  // Entered, the view stands where the actor's did: no cut.
  assert_eq!(view.get_camera(&read, at), before);

  // Forward held a second flies 10 m along `+z`; a quarter turn right then faces `+x`; the actor's view is unmoved.
  viewpoint.press_free(press(MovementAction::Forward, true), at);
  assert_near(
    view.get_camera(&read, at + Duration::from_secs(1)).position,
    Vec3::new(4.0, 5.0, 16.0),
  );
  viewpoint.turn_free(
    std::f32::consts::FRAC_PI_2 / 0.0025,
    0.0,
    0.0025,
    at + Duration::from_secs(1),
  );

  let turned: MovementCamera = view.get_camera(&read, at + Duration::from_secs(2));

  assert_near(turned.position, Vec3::new(14.0, 5.0, 16.0));
  assert_near(turned.get_forward(), Vec3::X);
  assert_eq!(viewpoint.get_actor_camera(&feed, &read, at), before);
  assert_eq!(viewpoint.get_look().take_changed(), None, "the look never turned");
}

#[test]
fn draws_the_actor_view_from_the_latest_tick_on_leaving() {
  let at: Instant = Instant::now();
  let actor: MovementCamera = MovementCamera::looking_at(Vec3::new(4.0, 5.0, 6.0), Vec3::new(5.0, 5.0, 6.0));
  let feed: Arc<LoopFeed<GameFrame>> = publish_standing(actor, at);
  let viewpoint: Arc<GameViewpoint> = Arc::new(GameViewpoint::default());
  let view: GameViewFeed = GameViewFeed::new(Arc::clone(&feed), Arc::clone(&viewpoint), WorldFedCamera::default());

  viewpoint.get_look().face(actor.get_heading());
  assert!(viewpoint.follow_free(MovementCamera::looking_at(Vec3::new(400.0, 90.0, 0.0), Vec3::ZERO), at));
  viewpoint.press_free(press(MovementAction::Back, true), at);

  let read: LoopRead<GameFrame> = feed.read(at).expect("a frame");

  assert_near(view.get_camera(&read, at).position, Vec3::new(400.0, 90.0, 0.0));
  assert!(viewpoint.follow_actor());
  assert!(!viewpoint.follow_actor(), "left once");

  // The actor's view afresh: where the latest tick stands, facing the look, nothing of the flight carried.
  let left: MovementCamera = view.get_camera(&read, at + Duration::from_secs(1));

  assert_near(left.position, actor.position);
  assert_near(left.get_forward(), actor.get_forward());
}

#[test]
fn flies_the_free_camera_while_the_loop_is_held() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game_loop: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), state()),
    clock,
    LoopSession {
      paused_by: Some(GamePauseReason::DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the loop starts");
  let viewpoint: Arc<GameViewpoint> = Arc::new(GameViewpoint::default());
  let view: GameViewFeed = GameViewFeed::new(
    Arc::clone(game_loop.get_feed()),
    Arc::clone(&viewpoint),
    WorldFedCamera::default(),
  );
  let deadline: Instant = Instant::now() + WAIT;

  while game_loop.get_feed().get_latest().is_none() {
    assert!(Instant::now() < deadline, "the loop never published its first frame");
    std::thread::sleep(Duration::from_millis(1));
  }

  let paused: LoopRead<GameFrame> = read(&game_loop);
  let at: Instant = Instant::now();

  assert!(game_loop.get_feed().is_paused());
  assert!(viewpoint.follow_free(MovementCamera::default(), at));
  viewpoint.press_free(press(MovementAction::Up, true), at);

  // Two frames half a second apart stand 5 m apart while the loop stands at one tick.
  let first: Vec3 = view.get_camera(&paused, at + Duration::from_millis(500)).position;
  let second: Vec3 = view.get_camera(&paused, at + Duration::from_secs(1)).position;

  assert_near(second - first, Vec3::new(0.0, 5.0, 0.0));
  assert_eq!(read(&game_loop).latest.tick, paused.latest.tick);
}

/// The loop's tick, as the game runs it.
const TICK: Duration = Duration::from_millis(10);

/// The frame of tick `tick` whose camera stands at `position`, its velocity the difference from `before` over a tick,
/// as movement publishes it.
fn create_frame(tick: u64, position: Vec3, before: Vec3) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    state: GameFrame {
      camera: MovementCamera::facing(position, MovementHeading::default()),
      velocity: (position - before) / TICK.as_secs_f32(),
      feet: position,
      time_of_day: 0.0,
      elapsed: 0,
      time_factor: 1.0,
      poses: Vec::new(),
    },
  }
}

/// Where the actor's view is drawn at `now` from `ticks`, the camera's place at each tick from `start` on, every tick
/// published on time: the latest at or before `now` and the one before it, as the feed holds them.
fn draw_at(ticks: &[Vec3], start: Instant, now: Instant) -> Vec3 {
  let ticks_past: u128 = now.saturating_duration_since(start).as_nanos() / TICK.as_nanos();
  let latest: usize = usize::try_from(ticks_past).expect("it fits").clamp(1, ticks.len() - 1);
  let feed: LoopFeed<GameFrame> = LoopFeed::default();

  for index in [latest - 1, latest] {
    let before: Vec3 = ticks[index.saturating_sub(1)];
    let tick: u64 = u64::try_from(index).expect("it fits");

    feed.publish(
      start + TICK * u32::try_from(index).expect("it fits"),
      create_frame(tick, ticks[index], before),
    );
  }

  let read: LoopRead<GameFrame> = feed.read(now).expect("a frame");

  GameViewpoint::default().get_actor_camera(&feed, &read, now).position
}

/// Where the camera stands at `now` between `ticks` from `start` on, as the ticks move it.
fn stand_at(ticks: &[Vec3], start: Instant, now: Instant) -> Vec3 {
  let ticks_past: f32 = now.saturating_duration_since(start).as_secs_f32() / TICK.as_secs_f32();
  let index: usize = (ticks_past.floor() as usize).min(ticks.len() - 2);

  ticks[index].lerp(ticks[index + 1], ticks_past - index as f32)
}

#[test]
fn draws_a_steady_walk_where_the_actor_stands_at_each_frame_without_delay() {
  let start: Instant = Instant::now();
  // A run at 2.8 m/s along `+x`, rising gently: 2.8 cm and 0.4 mm a tick.
  let ticks: Vec<Vec3> = (0..40_u8)
    .map(|index| Vec3::new(0.028, 0.000_4, 0.0) * f32::from(index))
    .collect();

  // Frames at 60 and 144 a second, the first after the second tick.
  for period in [Duration::from_secs(1) / 60, Duration::from_secs(1) / 144] {
    let mut now: Instant = start + TICK * 2 + Duration::from_micros(300);

    while now < start + TICK * 38 {
      let drawn: Vec3 = draw_at(&ticks, start, now);

      assert!(
        drawn.abs_diff_eq(stand_at(&ticks, start, now), 5e-4),
        "{drawn} at {:?}",
        now - start
      );
      now += period;
    }
  }
}

#[test]
fn carries_a_one_tick_step_up_past_the_next_ticks_height_until_that_tick_comes() {
  let start: Instant = Instant::now();
  // A run along `+x` that steps up 5 cm in one tick, the fifth, and runs on level.
  let ticks: Vec<Vec3> = (0..10_u8)
    .map(|index| Vec3::new(0.028 * f32::from(index), if index >= 5 { 0.05 } else { 0.0 }, 0.0))
    .collect();
  let height_at = |offset: Duration| draw_at(&ticks, start, start + offset).y;

  // Just before the sixth tick the step's own speed has carried the view 4.5 cm over the level the actor stands at:
  // what the view does today, which a view drawn between the last two ticks would not.
  assert!(height_at(TICK * 5 + Duration::from_millis(9)) > 0.05 + 0.04);
  assert!(
    (height_at(TICK * 6) - 0.05).abs() < 1e-5,
    "back down once the next tick comes"
  );
}

#[test]
fn carries_the_view_no_further_than_the_most_ahead_past_a_late_tick() {
  let start: Instant = Instant::now();
  let ticks: [Vec3; 2] = [Vec3::ZERO, Vec3::new(0.028, 0.0, 0.0)];
  let at_tick: Instant = start + TICK;

  // At 2.8 m/s, carried 50 ms at most: 14 cm, however late the next tick.
  for late in [
    Duration::from_millis(50),
    Duration::from_millis(80),
    Duration::from_secs(1),
  ] {
    assert!(draw_at(&ticks, start, at_tick + late).abs_diff_eq(Vec3::new(0.028 + 0.14, 0.0, 0.0), 1e-4));
  }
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
    Arc::new(GameViewpoint::default()),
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
