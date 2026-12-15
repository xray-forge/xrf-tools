use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;

use crate::clock::loop_clock::LoopClock;
use crate::loop_stepper::LoopStepper;
use crate::model::loop_model::LoopModel;
use crate::model::loop_model_read::LoopModelRead;
use crate::model::loop_subscription::LoopSubscription;
use crate::record::loop_observer::LoopObserver;
use crate::record::loop_round_trip::LoopRoundTrip;
use crate::record::loop_session::LoopSession;
use crate::snapshot::loop_pace::LoopPace;
use crate::tests::test_state::{TestCommand, TestState};
use crate::thread::game_loop::GameLoop;
use crate::thread::loop_pause_reason::LoopPauseReason;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

const DEVELOPER: LoopPauseReason = LoopPauseReason::new("developer");

/// How often a read found its key and built its model.
#[derive(Debug, Default)]
struct ReadCounts {
  finds: AtomicUsize,
  builds: AtomicUsize,
}

impl ReadCounts {
  fn get_finds(&self) -> usize {
    self.finds.load(Ordering::Acquire)
  }

  fn get_builds(&self) -> usize {
    self.builds.load(Ordering::Acquire)
  }
}

/// Read of the state's speed, keyed by the speed alone, counting its calls.
struct SpeedRead(Arc<ReadCounts>);

impl LoopModelRead<TestState> for SpeedRead {
  type Model = f32;
  type Key = u32;

  fn find_key(&self, state: &TestState) -> u32 {
    self.0.finds.fetch_add(1, Ordering::AcqRel);

    state.speed.to_bits()
  }

  fn build(&self, state: &TestState) -> f32 {
    self.0.builds.fetch_add(1, Ordering::AcqRel);

    state.speed
  }
}

/// Witness keeping each tick's commands and every step's value.
struct CommandWitness(Arc<Mutex<Vec<String>>>);

impl LoopObserver<TestState> for CommandWitness {
  fn on_commands(&mut self, tick: u64, commands: &[TestCommand]) {
    let mut seen = self.0.lock().expect("the witness's lock");

    for command in commands {
      seen.push(format!("{tick}: {command:?}"));
    }
  }

  fn on_step(&mut self, stepper: &LoopStepper<TestState>) {
    let mut seen = self.0.lock().expect("the witness's lock");

    seen.push(format!(
      "{}: {}",
      stepper.get_time().tick,
      stepper.get_state().counter.value
    ));
  }

  fn on_restore(&mut self, from: u64, stepper: &LoopStepper<TestState>) {
    let mut seen = self.0.lock().expect("the witness's lock");

    seen.push(format!("restore {from} to {}", stepper.get_time().tick));
  }
}

/// Round trip putting back a clone of the state, equal to what it took.
struct CloneBack;

impl LoopRoundTrip<TestState> for CloneBack {
  fn round_trip(&mut self, _: u64, state: &mut TestState) -> XrfResult<()> {
    *state = state.clone();

    Ok(())
  }
}

/// Starts a loop held from tick 0 for `DEVELOPER`.
fn start_held(observer: Option<Box<dyn LoopObserver<TestState>>>) -> GameLoop<TestState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let stepper: LoopStepper<TestState> = LoopStepper::new(clock.get_step(), TestState::default());

  GameLoop::start(
    stepper,
    clock,
    LoopSession {
      observer,
      paused_by: Some(DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the thread starts")
}

/// Steps the held loop `ticks` ticks and waits until it holds still again, returning the tick it stands at.
fn step_still(game: &GameLoop<TestState>, ticks: u64) -> u64 {
  game
    .step(DEVELOPER, ticks)
    .recv_timeout(WAIT)
    .expect("the loop answers a step");

  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let LoopPace::Paused { tick, .. } = game.get_snapshots().get_pace() {
      return tick;
    }

    assert!(Instant::now() < deadline, "the loop never stood still");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Waits for the subscription's first model.
fn wait_latest(subscription: &LoopSubscription<f32>) -> Arc<LoopModel<f32>> {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let Some(latest) = subscription.get_latest() {
      return latest;
    }

    assert!(Instant::now() < deadline, "the loop never answered the subscription");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn reads_nothing_while_nothing_is_subscribed() {
  let counts: Arc<ReadCounts> = Arc::default();
  let _unsubscribed: SpeedRead = SpeedRead(Arc::clone(&counts));
  let game: GameLoop<TestState> = start_held(None);

  game.send(TestCommand::SetSpeed(2.0)).expect("the loop takes commands");

  assert_eq!(step_still(&game, 5), 5);
  assert_eq!(counts.get_finds(), 0);
  assert_eq!(counts.get_builds(), 0);
}

#[test]
fn builds_once_on_arrival_and_again_only_when_its_key_changes() {
  let counts: Arc<ReadCounts> = Arc::default();
  let game: GameLoop<TestState> = start_held(None);
  let subscription: LoopSubscription<f32> = game.subscribe(SpeedRead(Arc::clone(&counts)));
  let first: Arc<LoopModel<f32>> = wait_latest(&subscription);

  assert_eq!(*first, LoopModel { tick: 0, model: 0.0 });
  assert_eq!(counts.get_builds(), 1);

  // Each frame finds the key again, and an unchanged key builds nothing.
  assert_eq!(step_still(&game, 5), 5);
  assert_eq!(counts.get_finds(), 6);
  assert_eq!(counts.get_builds(), 1);
  assert!(Arc::ptr_eq(
    &first,
    &subscription.get_latest().expect("the model stands")
  ));

  game.send(TestCommand::SetSpeed(2.0)).expect("the loop takes commands");

  assert_eq!(step_still(&game, 3), 8);
  assert_eq!(counts.get_builds(), 2, "the key changed at tick 6 alone");
  assert_eq!(
    *subscription.get_latest().expect("the model stands"),
    LoopModel { tick: 6, model: 2.0 }
  );
}

#[test]
fn reads_no_more_once_its_handle_is_dropped() {
  let counts: Arc<ReadCounts> = Arc::default();
  let game: GameLoop<TestState> = start_held(None);
  let subscription: LoopSubscription<f32> = game.subscribe(SpeedRead(Arc::clone(&counts)));

  wait_latest(&subscription);
  drop(subscription);
  game.send(TestCommand::SetSpeed(2.0)).expect("the loop takes commands");
  step_still(&game, 5);

  assert_eq!(
    counts.get_finds(),
    1,
    "a dropped handle's read is let go before it reads"
  );
  assert_eq!(counts.get_builds(), 1);
}

#[test]
fn answers_a_subscription_arriving_while_held_at_once_without_a_tick() {
  let counts: Arc<ReadCounts> = Arc::default();
  let game: GameLoop<TestState> = start_held(None);

  game.send(TestCommand::SetSpeed(2.0)).expect("the loop takes commands");
  assert_eq!(step_still(&game, 4), 4);

  let subscription: LoopSubscription<f32> = game.subscribe(SpeedRead(Arc::clone(&counts)));

  assert_eq!(*wait_latest(&subscription), LoopModel { tick: 4, model: 2.0 });
  assert_eq!(
    game.get_snapshots().get_pace(),
    LoopPace::Paused {
      tick: 4,
      holds: vec![DEVELOPER]
    },
    "the loop still holds where it stood"
  );
}

#[test]
fn builds_again_after_a_load_whatever_its_key() {
  let counts: Arc<ReadCounts> = Arc::default();
  let game: GameLoop<TestState> = start_held(None);
  let subscription: LoopSubscription<f32> = game.subscribe(SpeedRead(Arc::clone(&counts)));

  wait_latest(&subscription);
  step_still(&game, 2);
  game
    .restore(40, |_: &mut TestState| Ok(()))
    .recv_timeout(WAIT)
    .expect("an answer")
    .expect("restored");

  assert_eq!(counts.get_builds(), 2, "a load replaced the state the key was found on");
  assert_eq!(
    *subscription.get_latest().expect("the model stands"),
    LoopModel { tick: 40, model: 0.0 }
  );
}

/// Subscriptions are no commands: a session with one witnesses the same commands and steps as one without.
#[test]
fn leaves_what_the_observer_sees_as_it_is_without_a_subscription() {
  let witness = |is_subscribed: bool| {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let game: GameLoop<TestState> = start_held(Some(Box::new(CommandWitness(Arc::clone(&seen)))));
    let subscription: Option<LoopSubscription<f32>> = is_subscribed.then(|| game.subscribe(SpeedRead(Arc::default())));

    game.send(TestCommand::Add(1.0)).expect("the loop takes commands");
    step_still(&game, 3);
    game.send(TestCommand::SetSpeed(1.5)).expect("the loop takes commands");
    step_still(&game, 3);

    if let Some(subscription) = &subscription {
      assert_eq!(
        *subscription.get_latest().expect("the model stands"),
        LoopModel { tick: 4, model: 1.5 }
      );
    }

    drop(game);

    let seen: Vec<String> = seen.lock().expect("the witness's lock").clone();

    seen
  };
  let unsubscribed: Vec<String> = witness(false);

  assert_eq!(unsubscribed.len(), 8, "{unsubscribed:?}");
  assert_eq!(witness(true), unsubscribed);
}

/// A round trip puts back what may hold the same rows under other change stamps, so a key found before it no longer
/// stands: an equal state coming back still builds the model again.
#[test]
fn builds_again_after_each_round_trip_even_one_coming_back_equal() {
  let counts: Arc<ReadCounts> = Arc::default();
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<TestState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), TestState::default()),
    clock,
    LoopSession {
      round_trip: Some(Box::new(CloneBack)),
      paused_by: Some(DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the thread starts");
  let subscription: LoopSubscription<f32> = game.subscribe(SpeedRead(Arc::clone(&counts)));

  wait_latest(&subscription);

  assert_eq!(step_still(&game, 3), 3);
  assert_eq!(
    counts.get_builds(),
    4,
    "built on arrival, then after each of the three round trips"
  );
  assert_eq!(
    *subscription.get_latest().expect("the model stands"),
    LoopModel { tick: 3, model: 0.0 }
  );
  assert_eq!(
    game
      .snapshot(|stepper| stepper.get_restores())
      .recv_timeout(WAIT)
      .expect("a snapshot"),
    0,
    "a round trip is no load, so frames do not tell it apart"
  );
}
