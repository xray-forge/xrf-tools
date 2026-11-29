use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopClock, LoopSession, LoopStatus, LoopStepper};
use xrf_game_objects::ObjectId;

use crate::read::game_panel_read::GamePanelRead;
use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;
use crate::tests::fixtures::state;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// The panels' period between two reads.
const PERIOD: Duration = Duration::from_millis(250);

/// A read counting how many times the loop ran it, answering that count.
struct CountedRead {
  reads: Arc<AtomicUsize>,
}

impl GameRead for CountedRead {
  type Report = usize;

  fn read(self, _: &LoopStepper<GameState>) -> usize {
    self.reads.fetch_add(1, Ordering::SeqCst) + 1
  }

  fn describe(_: usize) -> ConsoleAnswer {
    ConsoleAnswer::succeed(Vec::new())
  }
}

/// A loop stepping `state`.
fn start(state: GameState) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, LoopSession::default()).expect("the loop starts")
}

/// Polls `read` at `at` until its read in flight is answered or lost.
fn wait_answer(read: &mut GamePanelRead<CountedRead>, at: Instant) {
  let deadline: Instant = Instant::now() + WAIT;

  while !read.poll(at) && !read.is_lost() {
    assert!(Instant::now() < deadline, "the read never ended");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn keeps_one_read_in_flight_and_asks_the_next_once_its_period_passed() {
  let game: GameLoop<GameState> = start(state());
  let reads: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let counted = || CountedRead {
    reads: Arc::clone(&reads),
  };
  let mut read: GamePanelRead<CountedRead> = GamePanelRead::every(PERIOD);
  let start: Instant = Instant::now();

  assert_eq!(read.get_report(), None);
  assert_eq!(read.get_age(start), None);
  assert!(read.ask_if_due(&game, counted(), start), "the first is asked at once");
  assert!(
    !read.ask_if_due(&game, counted(), start + PERIOD * 4),
    "never two in flight, however long the first takes"
  );

  wait_answer(&mut read, start + Duration::from_millis(10));

  assert_eq!(read.get_report(), Some(&1));
  assert_eq!(
    read.get_age(start + Duration::from_millis(110)),
    Some(Duration::from_millis(100))
  );
  assert!(
    !read.ask_if_due(&game, counted(), start + Duration::from_millis(200)),
    "not before the period passed since the last was asked"
  );
  assert!(read.ask_if_due(&game, counted(), start + PERIOD));

  wait_answer(&mut read, start + PERIOD);

  assert_eq!(read.get_report(), Some(&2));
  assert_eq!(reads.load(Ordering::SeqCst), 2, "the loop ran each read asked, once");
  assert!(!read.is_lost());

  // A read let go as its panel shut is never taken: the report and its age stay the last one's.
  assert!(read.ask_if_due(&game, counted(), start + PERIOD * 2));
  read.let_go();

  assert!(!read.poll(start + PERIOD * 8));
  assert_eq!(read.get_report(), Some(&2));
  assert_eq!(read.get_age(start + PERIOD * 8), Some(PERIOD * 7));
  assert!(
    read.ask_if_due(&game, counted(), start + PERIOD * 8),
    "nothing in flight once let go"
  );
}

#[test]
fn asks_at_once_when_told_letting_go_of_the_read_in_flight() {
  let game: GameLoop<GameState> = start(state());
  let reads: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let counted = || CountedRead {
    reads: Arc::clone(&reads),
  };
  let mut read: GamePanelRead<CountedRead> = GamePanelRead::every(PERIOD);
  let start: Instant = Instant::now();

  assert!(read.ask_if_due(&game, counted(), start));

  read.ask(&game, counted(), start + Duration::from_millis(1));
  wait_answer(&mut read, start + Duration::from_millis(10));

  // The loop ran both, but only the second's answer is taken: the first was let go before it came.
  assert_eq!(read.get_report(), Some(&2));
  assert!(
    !read.ask_if_due(&game, counted(), start + Duration::from_millis(200)),
    "the period runs from the read asked at once"
  );
}

#[test]
fn says_a_read_is_lost_once_its_loop_stopped_before_answering() {
  let mut faulting: GameState = state();

  // A game with no record of its player faults at its first step, which ends the loop's thread.
  faulting.progress.player = ObjectId::of_index(9_999);

  let game: GameLoop<GameState> = start(faulting);
  let deadline: Instant = Instant::now() + WAIT;

  while game.get_feed().get_status() == LoopStatus::Running {
    assert!(Instant::now() < deadline, "the loop never stopped");
    std::thread::sleep(Duration::from_millis(1));
  }

  let mut read: GamePanelRead<CountedRead> = GamePanelRead::every(PERIOD);
  let now: Instant = Instant::now();

  assert!(read.ask_if_due(
    &game,
    CountedRead {
      reads: Arc::new(AtomicUsize::new(0)),
    },
    now
  ));

  wait_answer(&mut read, now);

  assert!(read.is_lost());
  assert_eq!(read.get_report(), None);
}
