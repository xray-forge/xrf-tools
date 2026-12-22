use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex};
use std::task::{Wake, Waker};
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};

use crate::clock::loop_clock::LoopClock;
use crate::loop_stepper::LoopStepper;
use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_logged_restore::LoopLoggedRestore;
use crate::record::loop_observer::LoopObserver;
use crate::record::loop_replay::LoopReplay;
use crate::record::loop_round_trip::LoopRoundTrip;
use crate::record::loop_session::LoopSession;
use crate::snapshot::loop_frame::LoopFrame;
use crate::snapshot::loop_pace::LoopPace;
use crate::snapshot::loop_status::LoopStatus;
use crate::state::loop_outcome::LoopOutcome;
use crate::tests::test_state::{TestCommand, TestFrame, TestState};
use crate::thread::game_loop::GameLoop;
use crate::thread::loop_answer::LoopAnswer;
use crate::thread::loop_error::LoopError;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_step_taken::LoopStepTaken;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Hold names the tests use, as two requesters would.
const DEVELOPER: LoopPauseReason = LoopPauseReason::new("developer");
const MENU: LoopPauseReason = LoopPauseReason::new("menu");

fn start() -> GameLoop<TestState> {
  start_session(LoopSession::default())
}

fn start_session(session: LoopSession<TestState>) -> GameLoop<TestState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let stepper: LoopStepper<TestState> = LoopStepper::new(clock.get_step(), TestState::default());

  GameLoop::start(stepper, clock, session).expect("the thread starts")
}

fn start_unbegun(speed: f32, session: LoopSession<TestState>) -> XrfResult<GameLoop<TestState>> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let state: TestState = TestState {
    speed,
    begins_at_step: true,
    ..TestState::default()
  };

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, session)
}

/// Witnessed session: each tick's commands and every step's value, starting at tick 1, and the loads put in place,
/// each ending the log of the commands before it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Witnessed {
  log: LoopCommandLog<TestCommand>,
  values: Vec<f32>,
  restores: Vec<WitnessedRestore>,
  earlier: Vec<LoopCommandLog<TestCommand>>,
}

/// A load the observer saw: the tick it was put in place at, the tick it stands at and the counter it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
struct WitnessedRestore {
  from: u64,
  to: u64,
  value: f32,
}

/// Witness storing what it sees for the test.
struct TestObserver(Arc<Mutex<Witnessed>>);

impl LoopObserver<TestState> for TestObserver {
  fn on_commands(&mut self, tick: u64, commands: &[TestCommand]) {
    let mut witnessed = self.0.lock().expect("the observer's lock");

    for command in commands {
      witnessed.log.push(tick, *command).expect("ticks in order");
    }
  }

  fn on_step(&mut self, stepper: &LoopStepper<TestState>) {
    let mut witnessed = self.0.lock().expect("the observer's lock");

    witnessed.values.push(stepper.get_state().counter.value);
    witnessed.log.end_at(stepper.get_time().tick);
  }

  fn on_restore(&mut self, from: u64, stepper: &LoopStepper<TestState>) {
    let mut witnessed = self.0.lock().expect("the observer's lock");
    let mut before: LoopCommandLog<TestCommand> = std::mem::take(&mut witnessed.log);

    before.end_at(from);
    witnessed.earlier.push(before);
    witnessed.restores.push(WitnessedRestore {
      from,
      to: stepper.get_time().tick,
      value: stepper.get_state().counter.value,
    });
  }
}

/// Round trip putting back a clone of the state, setting the counter to 42 at tick 3 and failing at `failing_at`, which
/// keeps every tick it was handed.
struct TestRoundTrip {
  ticks: Arc<Mutex<Vec<u64>>>,
  failing_at: Option<u64>,
}

impl LoopRoundTrip<TestState> for TestRoundTrip {
  fn round_trip(&mut self, tick: u64, state: &mut TestState) -> XrfResult<()> {
    self.ticks.lock().expect("the round trip's lock").push(tick);

    if self.failing_at == Some(tick) {
      return Err(XrfError::invalid("the state did not come back"));
    }

    let mut back: TestState = state.clone();

    if tick == 3 {
      back.counter.value = 42.0;
    }

    *state = back;

    Ok(())
  }
}

/// Witnessed session and its record.
struct Watched {
  thread: GameLoop<TestState>,
  witnessed: Arc<Mutex<Witnessed>>,
}

impl Watched {
  /// Starts a witnessed session, live or replaying `replay`, held by `paused_by` when given.
  fn start(replay: Option<LoopReplay<TestState>>, paused_by: Option<LoopPauseReason>) -> Self {
    let witnessed: Arc<Mutex<Witnessed>> = Arc::new(Mutex::new(Witnessed::default()));
    let thread: GameLoop<TestState> = start_session(LoopSession {
      replay,
      observer: Some(Box::new(TestObserver(Arc::clone(&witnessed)))),
      round_trip: None,
      waker: None,
      paused_by,
      is_fast_forward: false,
    });

    Self { thread, witnessed }
  }

  fn send(&self, command: TestCommand) {
    self.thread.send(command).expect("the thread takes commands");
  }

  fn read(&self) -> Witnessed {
    self.witnessed.lock().expect("the observer's lock").clone()
  }
}

/// Records a live session of three commands over a dozen ticks and returns what its observer saw.
fn record() -> Witnessed {
  let watched: Watched = Watched::start(None, None);

  watched.send(TestCommand::Add(2.0));
  wait_past(&watched.thread, 3);
  watched.send(TestCommand::SetSpeed(1.5));
  wait_past(&watched.thread, 8);
  watched.send(TestCommand::Add(-4.0));
  wait_past(&watched.thread, 12);

  // Stopped, the session is whole: nothing more is witnessed.
  drop(watched.thread);

  let witnessed: Witnessed = watched.witnessed.lock().expect("the observer's lock").clone();

  witnessed
}

/// Reads the loop's tick between ticks.
fn read_tick(thread: &GameLoop<TestState>) -> u64 {
  let answer: Receiver<u64> = thread.snapshot(|stepper| stepper.get_time().tick);

  answer.recv_timeout(WAIT).expect("the loop answers a snapshot")
}

/// Waits until the loop passed `tick`.
fn wait_past(thread: &GameLoop<TestState>, tick: u64) {
  let deadline: Instant = Instant::now() + WAIT;

  while read_tick(thread) <= tick {
    assert!(Instant::now() < deadline, "the loop never passed tick {tick}");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Holds the loop for `reason`, returning its pace once taken.
fn pause(thread: &GameLoop<TestState>, reason: LoopPauseReason) -> LoopPace {
  thread
    .pause(reason)
    .recv_timeout(WAIT)
    .expect("the loop answers a pause")
    .pace
}

/// Releases the hold for `reason`, returning how it was taken.
fn resume(thread: &GameLoop<TestState>, reason: LoopPauseReason) -> LoopPaceTaken {
  thread
    .resume(reason)
    .recv_timeout(WAIT)
    .expect("the loop answers a resume")
}

/// Holds the loop for `reason`, returning the tick it stops at.
fn pause_at(thread: &GameLoop<TestState>, reason: LoopPauseReason) -> u64 {
  match pause(thread, reason) {
    LoopPace::Paused { tick, .. } => tick,
    pace => panic!("a pause left the loop {pace}"),
  }
}

/// Steps the loop `ticks` ticks for `reason`, returning how it was taken.
fn step(thread: &GameLoop<TestState>, reason: LoopPauseReason, ticks: u64) -> LoopStepTaken {
  thread
    .step(reason, ticks)
    .recv_timeout(WAIT)
    .expect("the loop answers a step")
}

/// Waits until the published pace is still, returning its tick.
fn wait_still(thread: &GameLoop<TestState>) -> u64 {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let LoopPace::Paused { tick, .. } = thread.get_snapshots().get_pace() {
      return tick;
    }

    assert!(Instant::now() < deadline, "the loop never stood still");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Waker counting its wakes.
#[derive(Default)]
struct CountingWake(AtomicU64);

impl Wake for CountingWake {
  fn wake(self: Arc<Self>) {
    self.wake_by_ref();
  }

  fn wake_by_ref(self: &Arc<Self>) {
    self.0.fetch_add(1, Ordering::AcqRel);
  }
}

#[test]
fn wakes_its_reader_to_each_published_frame_and_to_its_stop() {
  let wakes: Arc<CountingWake> = Arc::new(CountingWake::default());
  let thread: GameLoop<TestState> = start_session(LoopSession {
    waker: Some(Waker::from(Arc::clone(&wakes))),
    ..LoopSession::default()
  });

  let snapshots = Arc::clone(thread.get_snapshots());
  let deadline: Instant = Instant::now() + WAIT;

  // Watched through the snapshots, as a snapshot would wake it too.
  while snapshots.get_latest().is_none_or(|frame| frame.tick <= 3) {
    assert!(Instant::now() < deadline, "the loop never passed tick 3");
    std::thread::sleep(Duration::from_millis(1));
  }

  drop(thread);

  // The frame published at the start wakes nobody, as its reader is only then handed the loop; each tick's does, and
  // the stop adds one.
  let stepped: u64 = snapshots.get_latest().expect("a frame").tick;

  assert_eq!(snapshots.get_status(), LoopStatus::Stopped);
  assert_eq!(wakes.0.load(Ordering::Acquire), stepped + 1);
}

#[test]
fn wakes_its_reader_once_a_snapshot_is_answered_while_paused() {
  let wakes: Arc<CountingWake> = Arc::new(CountingWake::default());
  let thread: GameLoop<TestState> = start_session(LoopSession {
    waker: Some(Waker::from(Arc::clone(&wakes))),
    ..LoopSession::default()
  });

  // A snapshot read on the loop's thread counts every wake before its own, which follows its answer: the pause's and
  // the frames' before it among them, as the thread wakes in order.
  let count = |thread: &GameLoop<TestState>| -> u64 {
    let wakes: Arc<CountingWake> = Arc::clone(&wakes);

    thread
      .snapshot(move |_| wakes.0.load(Ordering::Acquire))
      .recv_timeout(WAIT)
      .expect("a paused loop answers a snapshot")
  };
  let wait_for = |count: u64| {
    let deadline: Instant = Instant::now() + WAIT;

    while wakes.0.load(Ordering::Acquire) < count {
      assert!(Instant::now() < deadline, "an answered snapshot woke nobody");
      std::thread::sleep(Duration::from_millis(1));
    }
  };

  pause(&thread, DEVELOPER);

  let before: u64 = count(&thread);

  wait_for(before + 1);
  assert_eq!(count(&thread), before + 1, "the first answer's wake alone came between");
  wait_for(before + 2);

  // A paused loop publishes no frame, so the answers' own wakes are the only ones however long it stands.
  std::thread::sleep(Duration::from_millis(30));
  assert_eq!(wakes.0.load(Ordering::Acquire), before + 2);
}

#[test]
fn says_a_snapshot_will_never_be_answered_once_it_stopped() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 1);
  thread.send(TestCommand::Fail).expect("the thread takes commands");

  let deadline: Instant = Instant::now() + WAIT;

  while thread.get_snapshots().get_status() == LoopStatus::Running {
    assert!(Instant::now() < deadline, "the loop never faulted");
    std::thread::sleep(Duration::from_millis(1));
  }

  // Told so as the thread lets its channel go, rather than left to time out.
  let answer: Receiver<u64> = thread.snapshot(|stepper| stepper.get_time().tick);

  assert_eq!(answer.recv_timeout(WAIT), Err(RecvTimeoutError::Disconnected));
  // Its channels let go, as the thread's last act, a command sent is refused as stopped.
  let deadline: Instant = Instant::now() + WAIT;

  while thread.send(TestCommand::Add(1.0)) != Err(LoopError::Stopped) {
    assert!(Instant::now() < deadline, "a stopped loop took a command");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn steps_on_its_thread_and_takes_commands_until_dropped() {
  let thread: GameLoop<TestState> = start();

  assert_eq!(thread.get_snapshots().get_latest().map(|frame| frame.tick), Some(0));

  thread.send(TestCommand::Add(7.0)).expect("the thread takes commands");

  let deadline: Instant = Instant::now() + WAIT;

  while thread.get_snapshots().get_latest().map(|frame| frame.state) != Some(TestFrame(7.0)) {
    assert!(Instant::now() < deadline, "the command never reached a published frame");
    std::thread::sleep(Duration::from_millis(1));
  }

  let snapshots = Arc::clone(thread.get_snapshots());

  drop(thread);

  // Stopped, it says so; a stopped thread refusing commands is the fault test's.
  assert_eq!(snapshots.get_status(), LoopStatus::Stopped);
}

#[test]
fn queues_every_steps_events_in_tick_order() {
  let thread: GameLoop<TestState> = start();

  thread
    .send(TestCommand::SetSpeed(1.0))
    .expect("the thread takes commands");
  wait_past(&thread, 20);

  let events = thread.get_events().take();
  let ticks: Vec<u64> = events.iter().map(|event| event.tick).collect();

  // One a step, none skipped however rarely they are taken: the value rises by one each tick after the speed is set.
  assert!(ticks.len() >= 20);
  assert!(ticks.windows(2).all(|pair| pair[1] == pair[0] + 1), "{ticks:?}");
  assert!(events.windows(2).all(|pair| pair[1].event - pair[0].event <= 1.0));
}

#[test]
fn stops_on_a_steps_fault_and_says_why() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 2);
  thread.send(TestCommand::Fail).expect("the thread takes commands");

  let deadline: Instant = Instant::now() + WAIT;

  let status: LoopStatus = loop {
    let status: LoopStatus = thread.get_snapshots().get_status();

    if status != LoopStatus::Running {
      break status;
    }

    assert!(Instant::now() < deadline, "the loop never faulted");
    std::thread::sleep(Duration::from_millis(1));
  };

  assert!(
    matches!(&status, LoopStatus::Faulted { message, .. } if message.contains("told to fail")),
    "{status:?}"
  );
  // It steps no further, so no command reaches it.
  assert!(
    thread
      .snapshot(|stepper| stepper.get_time().tick)
      .recv_timeout(WAIT)
      .is_err()
  );
}

#[test]
fn holds_its_ticks_and_commands_while_paused_and_answers_snapshots_meanwhile() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 2);

  let paused: u64 = pause_at(&thread, DEVELOPER);

  thread
    .send(TestCommand::Add(3.0))
    .expect("the thread takes commands while paused");
  std::thread::sleep(Duration::from_millis(30));

  let value: f32 = thread
    .snapshot(|stepper| stepper.get_state().counter.value)
    .recv_timeout(WAIT)
    .expect("a paused loop answers a snapshot");

  assert_eq!(read_tick(&thread), paused);
  assert_eq!(value, 0.0, "a command waits for the loop to step again");

  thread.resume(DEVELOPER);
  wait_past(&thread, paused);

  let value: f32 = thread
    .snapshot(|stepper| stepper.get_state().counter.value)
    .recv_timeout(WAIT)
    .expect("a running loop answers a snapshot");

  assert_eq!(
    value, 3.0,
    "the waiting command was taken by the first tick after resuming"
  );
}

#[test]
fn replays_a_witnessed_session_to_the_same_values_then_takes_live_commands() {
  let recorded: Witnessed = record();
  let end: u64 = recorded.log.get_end();

  assert_eq!(recorded.log.len(), 3);
  assert_eq!(recorded.values.len() as u64, end);

  let watched: Watched = Watched::start(Some(recorded.log.clone().into()), None);

  assert!(watched.thread.is_replaying());
  // A live command sent while the session replays is let go, and the sender is told so.
  assert_eq!(
    watched.thread.send(TestCommand::Add(100.0)),
    Err(LoopError::Replaying { end })
  );
  wait_past(&watched.thread, end);
  assert!(!watched.thread.is_replaying());
  // What a tick did stays replayed by its tick, however late presentation plays it.
  assert!(watched.thread.is_replayed(end - 1));
  assert!(!watched.thread.is_replayed(end));
  // Replayed at the recording's pace, its ticks are not fast-forwarded.
  assert!(!watched.thread.is_fast_forwarded(end - 1));

  let replayed: Witnessed = watched.read();

  assert_eq!(replayed.values[..end as usize], recorded.values[..]);
  assert_eq!(replayed.log.len(), 3, "{:?}", replayed.log);

  // Past the recorded session's end the loop is played on from.
  watched.send(TestCommand::Add(1_000.0));

  let deadline: Instant = Instant::now() + WAIT;

  while watched.read().log.len() < 4 {
    assert!(Instant::now() < deadline, "the loop never took a live command");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn fast_forwards_a_replay_to_the_same_values_then_ticks_at_its_clocks_rate() {
  /// Ten seconds of ticks at the clock's rate, which a fast-forward steps in a fraction of that.
  const END: u64 = 1_000;

  let mut recorded: Witnessed = record();

  recorded.log.end_at(END);

  let witnessed: Arc<Mutex<Witnessed>> = Arc::new(Mutex::new(Witnessed::default()));
  let started: Instant = Instant::now();
  let thread: GameLoop<TestState> = start_session(LoopSession {
    replay: Some(recorded.log.clone().into()),
    observer: Some(Box::new(TestObserver(Arc::clone(&witnessed)))),
    is_fast_forward: true,
    ..LoopSession::default()
  });

  wait_past(&thread, END);

  assert!(
    started.elapsed() < Duration::from_secs(2),
    "ten seconds of ticks took {:?}",
    started.elapsed()
  );

  let replayed: Witnessed = witnessed.lock().expect("the observer's lock").clone();

  assert_eq!(replayed.values[..recorded.values.len()], recorded.values[..]);
  assert_eq!(replayed.log.len(), 3, "{:?}", replayed.log);
  // The replay's ticks are told fast-forwarded, for presentation to leave their moments out; none after its end.
  assert!(thread.is_fast_forwarded(END - 1));
  assert!(!thread.is_fast_forwarded(END));

  // Past the replay's end the clock runs from that moment, without racing to catch up the replayed time.
  let ended: u64 = read_tick(&thread);

  std::thread::sleep(Duration::from_millis(200));

  let later: u64 = read_tick(&thread);

  assert!(later > ended, "the loop plays on past the replay");
  assert!(later - ended < 100, "{} ticks in 0.2 s", later - ended);
}

#[test]
fn answers_a_command_sent_with_a_reply_at_the_tick_that_takes_it_taken_or_refused() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 1);

  let paused: u64 = pause_at(&thread, DEVELOPER);
  let added: Receiver<LoopAnswer<String>> = thread
    .send_answered(TestCommand::Add(2.0))
    .expect("the thread takes commands while paused");

  // Sent alone, as the player sends, between two answered ones: its outcome goes to nobody, and each answer to its own.
  thread.send(TestCommand::Add(3.0)).expect("the thread takes commands");

  let refused: Receiver<LoopAnswer<String>> = thread
    .send_answered(TestCommand::Refuse)
    .expect("the thread takes commands while paused");

  std::thread::sleep(Duration::from_millis(30));
  assert_eq!(
    added.try_recv(),
    Err(TryRecvError::Empty),
    "a paused loop takes nothing until it steps"
  );

  step(&thread, DEVELOPER, 1);

  assert_eq!(
    added.recv_timeout(WAIT),
    Ok(LoopAnswer {
      tick: paused,
      outcome: LoopOutcome::Taken
    })
  );
  assert_eq!(
    refused.recv_timeout(WAIT),
    Ok(LoopAnswer {
      tick: paused,
      outcome: LoopOutcome::Refused(String::from(TestState::REFUSAL))
    })
  );
  assert_eq!(
    wait_still(&thread),
    paused + 1,
    "a refused command is taken by the tick all the same"
  );

  let value: f32 = thread
    .snapshot(|stepper| stepper.get_state().counter.value)
    .recv_timeout(WAIT)
    .expect("a paused loop answers a snapshot");

  assert_eq!(value, 5.0, "the refused command changed nothing");
}

#[test]
fn takes_a_command_sent_past_its_holds_in_one_tick_after_those_waiting_and_stands_held_again() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 1);
  pause(&thread, MENU);

  let paused: u64 = pause_at(&thread, DEVELOPER);
  let waiting: Receiver<LoopAnswer<String>> = thread
    .send_answered(TestCommand::SetSpeed(4.0))
    .expect("the thread takes commands while paused");
  let past: Receiver<LoopAnswer<String>> = thread
    .send_past_holds(TestCommand::SetSpeed(1.0))
    .expect("the thread takes commands while paused");

  for answer in [past, waiting] {
    assert_eq!(
      answer.recv_timeout(WAIT),
      Ok(LoopAnswer {
        tick: paused,
        outcome: LoopOutcome::Taken
      })
    );
  }

  // Time enough for a loop let go to run on.
  std::thread::sleep(Duration::from_millis(30));

  let (tick, value): (u64, f32) = thread
    .snapshot(|stepper| (stepper.get_time().tick, stepper.get_state().counter.value))
    .recv_timeout(WAIT)
    .expect("a held loop answers a snapshot");

  assert_eq!(
    (tick, value),
    (paused + 1, 1.0),
    "stepped once, the command sent past the holds taken last"
  );
  assert_eq!(
    thread.get_snapshots().get_pace(),
    LoopPace::Paused {
      tick: paused + 1,
      holds: vec![MENU, DEVELOPER],
    }
  );
}

#[test]
fn leaves_its_pace_alone_to_take_a_command_sent_past_holds_it_does_not_stand_by() {
  let thread: GameLoop<TestState> = start();

  thread
    .send_past_holds(TestCommand::Add(1.0))
    .expect("a running loop takes commands")
    .recv_timeout(WAIT)
    .expect("answered by its next tick");
  assert_eq!(thread.get_snapshots().get_pace(), LoopPace::Running);

  let LoopStepTaken { until, .. } = step(&thread, DEVELOPER, 20);

  thread
    .send_past_holds(TestCommand::Add(1.0))
    .expect("a stepping loop takes commands")
    .recv_timeout(WAIT)
    .expect("answered by its next tick");
  assert_eq!(wait_still(&thread), until, "the step runs on to its end");
}

#[test]
fn says_an_answer_will_never_come_once_the_loop_stopped_before_taking_its_command() {
  let thread: GameLoop<TestState> = start_session(LoopSession {
    paused_by: Some(DEVELOPER),
    ..LoopSession::default()
  });
  let answer: Receiver<LoopAnswer<String>> = thread
    .send_answered(TestCommand::Add(1.0))
    .expect("the thread takes commands while paused");

  drop(thread);

  assert_eq!(answer.recv_timeout(WAIT), Err(RecvTimeoutError::Disconnected));
}

#[test]
fn replays_a_refused_command_to_the_same_values_answering_nobody_and_refuses_an_answered_one_at_once() {
  let watched: Watched = Watched::start(None, None);

  watched.send(TestCommand::Add(2.0));
  wait_past(&watched.thread, 3);
  watched.send(TestCommand::Refuse);
  wait_past(&watched.thread, 6);
  drop(watched.thread);

  let recorded: Witnessed = watched.witnessed.lock().expect("the observer's lock").clone();
  let end: u64 = recorded.log.get_end();

  // The refused command is the tick's as much as the taken one: kept for the replay to refuse again.
  assert_eq!(recorded.log.len(), 2, "{:?}", recorded.log);

  let replaying: Watched = Watched::start(Some(recorded.log.clone().into()), None);

  assert_eq!(
    replaying.thread.send_answered(TestCommand::Add(100.0)).err(),
    Some(LoopError::Replaying { end }),
    "refused as it is sent, with nothing left waiting"
  );
  wait_past(&replaying.thread, end);
  assert_eq!(replaying.read().values[..end as usize], recorded.values[..]);

  // Played on from its end, a command with a reply is answered again.
  let answer: LoopAnswer<String> = replaying
    .thread
    .send_answered(TestCommand::Refuse)
    .expect("the replay ended")
    .recv_timeout(WAIT)
    .expect("answered");

  assert!(answer.tick >= end, "{answer:?}");
  assert_eq!(answer.outcome, LoopOutcome::Refused(String::from(TestState::REFUSAL)));
}

#[test]
fn steps_the_asked_ticks_at_its_rate_then_pauses_again() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 2);

  let paused: u64 = pause_at(&thread, DEVELOPER);
  let started: Instant = Instant::now();
  let taken: LoopStepTaken = step(&thread, DEVELOPER, 10);

  assert_eq!(
    taken,
    LoopStepTaken {
      from: paused,
      until: paused + 10
    }
  );

  let still: u64 = wait_still(&thread);

  // Ten ticks at 100 a second, each falling due a tick after the last, the first a tick after the step was taken.
  assert_eq!(still, paused + 10);
  assert!(
    started.elapsed() >= Duration::from_millis(90),
    "{:?}",
    started.elapsed()
  );
  assert_eq!(read_tick(&thread), still, "held still again once the step is done");
  assert_eq!(
    thread.get_snapshots().get_pace(),
    LoopPace::Paused {
      tick: still,
      holds: vec![DEVELOPER]
    }
  );
}

#[test]
fn ticks_only_once_every_named_hold_is_let_go() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 2);

  let paused: u64 = pause_at(&thread, DEVELOPER);

  assert_eq!(
    pause(&thread, MENU),
    LoopPace::Paused {
      tick: paused,
      holds: vec![DEVELOPER, MENU]
    }
  );

  // Letting go one hold, twice, leaves the other standing.
  for _ in 0..2 {
    assert_eq!(
      resume(&thread, DEVELOPER),
      LoopPaceTaken {
        pace: LoopPace::Paused {
          tick: paused,
          holds: vec![MENU]
        },
        ended_step: None
      }
    );
  }

  assert_eq!(read_tick(&thread), paused);
  assert_eq!(resume(&thread, MENU).pace, LoopPace::Running);
  wait_past(&thread, paused);
}

#[test]
fn publishes_its_pace_before_answering_a_step() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 1);

  let taken: LoopStepTaken = step(&thread, DEVELOPER, 50);

  assert_eq!(
    thread.get_snapshots().get_pace(),
    LoopPace::Stepping {
      until: taken.until,
      holds: vec![DEVELOPER]
    }
  );
  assert_eq!(wait_still(&thread), taken.until);
}

#[test]
fn steps_a_replay_tick_by_tick_to_the_same_values() {
  let recorded: Witnessed = record();
  let end: u64 = recorded.log.get_end();
  let watched: Watched = Watched::start(Some(recorded.log.clone().into()), Some(DEVELOPER));

  for tick in 1..=end {
    assert_eq!(step(&watched.thread, DEVELOPER, 1).until, tick);
    assert_eq!(wait_still(&watched.thread), tick);
  }

  let replayed: Witnessed = watched.read();

  assert_eq!(replayed.values, recorded.values);
  assert_eq!(replayed.log, recorded.log);
}

#[test]
fn starts_held_when_its_session_says_paused() {
  let thread: GameLoop<TestState> = start_session(LoopSession {
    paused_by: Some(DEVELOPER),
    ..LoopSession::default()
  });

  assert_eq!(
    thread.get_snapshots().get_pace(),
    LoopPace::Paused {
      tick: 0,
      holds: vec![DEVELOPER]
    }
  );
  assert_eq!(read_tick(&thread), 0);

  thread.resume(DEVELOPER);
  wait_past(&thread, 0);
}

#[test]
fn starts_a_state_not_yet_begun_by_stepping_its_first_tick_then_holds_a_paused_one() {
  let thread: GameLoop<TestState> = start_unbegun(
    1.0,
    LoopSession {
      paused_by: Some(DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the thread starts");
  let latest: Arc<LoopFrame<TestFrame>> = thread.get_snapshots().get_latest().expect("the first tick published");

  // The first frame is the first tick's; the start's own state was never published.
  assert_eq!((latest.tick, latest.state), (1, TestFrame(1.0)));
  assert_eq!(
    thread.get_snapshots().get_pace(),
    LoopPace::Paused {
      tick: 1,
      holds: vec![DEVELOPER]
    }
  );
  assert_eq!(read_tick(&thread), 1);
}

#[test]
fn starts_a_running_state_not_yet_begun_with_its_first_tick_published() {
  let thread: GameLoop<TestState> = start_unbegun(1.0, LoopSession::default()).expect("the thread starts");
  let latest: Arc<LoopFrame<TestFrame>> = thread.get_snapshots().get_latest().expect("the first tick published");

  assert!(latest.tick >= 1);
  wait_past(&thread, latest.tick);
}

#[test]
fn refuses_a_replay_taking_a_command_before_its_state_began() {
  let mut log: LoopCommandLog<TestCommand> = LoopCommandLog::default();

  log.push(0, TestCommand::Add(1.0)).expect("a first command");

  let refused: XrfError = start_unbegun(
    1.0,
    LoopSession {
      replay: Some(LoopReplay::from(log)),
      ..LoopSession::default()
    },
  )
  .err()
  .expect("the replay is refused");

  assert!(refused.to_string().contains("before its state has begun"), "{refused}");
}

#[test]
fn faults_once_a_state_has_not_begun_after_its_first_tick() {
  // At speed 0 its counter never moves, so it never begins.
  let thread: GameLoop<TestState> = start_unbegun(0.0, LoopSession::default()).expect("the thread starts");

  assert_eq!(
    thread.get_snapshots().get_status(),
    LoopStatus::Faulted {
      tick: 1,
      message: String::from("the state did not begin at its first step"),
    }
  );
  assert!(
    thread.get_snapshots().get_latest().is_none(),
    "no frame of it was published"
  );
}

#[test]
fn a_pause_for_the_reason_a_step_was_asked_by_ends_the_step_and_holds_where_it_stands() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 1);

  let taken: LoopStepTaken = step(&thread, DEVELOPER, 1_000);

  wait_past(&thread, taken.from + 2);

  let paused: LoopPaceTaken = thread
    .pause(DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop answers a pause");

  assert_eq!(paused.ended_step, Some(taken.until));

  let LoopPace::Paused { tick: paused, .. } = paused.pace else {
    panic!("a pause during its own step left the loop {}", paused.pace);
  };

  assert_eq!(
    thread.pause(DEVELOPER).recv_timeout(WAIT).map(|taken| taken.ended_step),
    Ok(None),
    "the step ended once"
  );
  assert!(paused < taken.until, "stopped short of the step's end");
  assert_eq!(read_tick(&thread), paused);
  // Only a loop that runs would move on in this time; a held one cannot, however long it is given.
  std::thread::sleep(Duration::from_millis(30));
  assert_eq!(read_tick(&thread), paused, "held, not running");
}

#[test]
fn a_pause_for_another_reason_leaves_a_step_running_under_it() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 1);

  let taken: LoopStepTaken = step(&thread, DEVELOPER, 20);

  assert!(matches!(pause(&thread, MENU), LoopPace::Stepping { until, .. } if until == taken.until));
  assert_eq!(wait_still(&thread), taken.until);
}

#[test]
fn letting_go_the_hold_a_step_was_asked_by_ends_the_step_and_runs() {
  let thread: GameLoop<TestState> = start();

  wait_past(&thread, 1);

  let taken: LoopStepTaken = step(&thread, DEVELOPER, 1_000);

  assert_eq!(
    resume(&thread, DEVELOPER),
    LoopPaceTaken {
      pace: LoopPace::Running,
      ended_step: Some(taken.until)
    }
  );
  wait_past(&thread, taken.from + 2);
  assert!(thread.get_snapshots().get_pace().is_running());
}

/// A restore replaces the state between ticks and moves the loop to the tick it names, the loop stepping on from there;
/// a refused load leaves the state and the tick as they were.
#[test]
fn restores_a_state_at_the_tick_it_was_saved_at() {
  let thread: GameLoop<TestState> = start();
  pause_at(&thread, DEVELOPER);

  let restored: Receiver<XrfResult<()>> = thread.restore(3, |state: &mut TestState| {
    state.counter.value = 42.0;

    Ok(())
  });

  restored.recv_timeout(WAIT).expect("an answer").expect("restored");

  let read = |thread: &GameLoop<TestState>| {
    thread
      .snapshot(|stepper| (stepper.get_time().tick, stepper.get_state().counter.value))
      .recv_timeout(WAIT)
      .expect("a snapshot")
  };

  assert_eq!(read(&thread), (3, 42.0));

  let refused: XrfResult<()> = thread
    .restore(9, |_: &mut TestState| Err(XrfError::invalid("not this one")))
    .recv_timeout(WAIT)
    .expect("an answer");

  assert!(refused.is_err());
  assert_eq!(read(&thread), (3, 42.0));

  resume(&thread, DEVELOPER);
  wait_past(&thread, 5);
}

/// A restore during a step ends it, as the tick it ran to was counted on the state replaced, and publishes the loop
/// held at the tick restored.
#[test]
fn ends_a_step_a_restore_moved_away_from() {
  let thread: GameLoop<TestState> = start();
  let tick: u64 = pause_at(&thread, DEVELOPER);

  step(&thread, DEVELOPER, 1_000_000);

  let restored: Receiver<XrfResult<()>> = thread.restore(tick + 1000, |_: &mut TestState| Ok(()));

  restored.recv_timeout(WAIT).expect("an answer").expect("restored");

  let to: u64 = tick + 1000;
  let still: u64 = wait_still(&thread);

  assert_eq!(still, to);
  assert_eq!(
    thread
      .snapshot(|stepper| stepper.get_time().tick)
      .recv_timeout(WAIT)
      .expect("a snapshot"),
    to
  );
}

/// A live load is told to the observer, so a recording keeps it, whatever tick it moves the loop to.
#[test]
fn tells_the_observer_a_load_it_put_in_place_so_a_recording_keeps_it() {
  let watched: Watched = Watched::start(None, None);
  let tick: u64 = pause_at(&watched.thread, DEVELOPER);

  watched
    .thread
    .restore(tick + 5, |state: &mut TestState| {
      state.counter.value = 7.0;

      Ok(())
    })
    .recv_timeout(WAIT)
    .expect("an answer")
    .expect("restored");

  assert_eq!(
    watched.read().restores,
    vec![WitnessedRestore {
      from: tick,
      to: tick + 5,
      value: 7.0,
    }]
  );
}

/// A replay takes each load its recording took, at the tick it was taken, steps on from the tick it was saved at with
/// the commands logged after it, and takes no load of its own until it ends.
#[test]
fn replays_the_loads_its_recording_took_where_it_took_them_and_refuses_its_own() {
  let mut before: LoopCommandLog<TestCommand> = LoopCommandLog::default();
  let mut after: LoopCommandLog<TestCommand> = LoopCommandLog::default();

  before.push(2, TestCommand::Add(2.0)).expect("in order");
  after.push(4, TestCommand::Add(1.0)).expect("in order");
  after.end_at(9);

  let mut replay: LoopReplay<TestState> = LoopReplay::from(before);

  replay
    .then(
      6,
      LoopLoggedRestore {
        tick: 3,
        load: Box::new(|state: &mut TestState| {
          state.counter.value = 100.0;

          Ok(())
        }),
      },
      after,
    )
    .expect("after the commands before it");

  let watched: Watched = Watched::start(Some(replay), Some(DEVELOPER));
  let own: XrfResult<()> = watched
    .thread
    .restore(1, |_: &mut TestState| Ok(()))
    .recv_timeout(WAIT)
    .expect("an answer");

  assert!(
    own
      .expect_err("refused")
      .to_string()
      .contains("takes no load of its own")
  );

  resume(&watched.thread, DEVELOPER);

  let deadline: Instant = Instant::now() + WAIT;

  while watched.thread.is_replaying() {
    assert!(Instant::now() < deadline, "the replay never ended");
    std::thread::sleep(Duration::from_millis(1));
  }

  let witnessed: Witnessed = watched.read();

  assert_eq!(
    witnessed.restores,
    vec![WitnessedRestore {
      from: 6,
      to: 3,
      value: 100.0,
    }]
  );
  assert_eq!(witnessed.earlier.len(), 1);
  assert_eq!(witnessed.earlier[0].len(), 1);
  assert_eq!(witnessed.earlier[0].get_end(), 6);
  // The command logged after the load, taken at tick 4 of the part it starts, and none live after the replay's end.
  assert_eq!(witnessed.log.len(), 1);
}

/// Returns the log of three commands, one at tick 3 and two at tick 6, the one at tick 3 and the first at tick 6 held
/// or awaited as `is_awaited` asks.
fn log_of_three(is_awaited: bool) -> LoopCommandLog<TestCommand> {
  let mut log: LoopCommandLog<TestCommand> = LoopCommandLog::default();
  let mut push = |tick: u64, name: &str, command: TestCommand| {
    if is_awaited {
      log.push_awaited(tick, String::from(name)).expect("in order");
    } else {
      log.push(tick, command).expect("in order");
    }
  };

  push(3, "speed", TestCommand::SetSpeed(1.5));
  push(6, "four", TestCommand::Add(4.0));
  log.push(6, TestCommand::SetSpeed(0.5)).expect("in order");
  log.end_at(12);

  log
}

/// Waits until the loop's replay waits for a command, returning its name.
fn wait_awaited(thread: &GameLoop<TestState>) -> String {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let Some(name) = thread.get_snapshots().get_awaited() {
      return name;
    }

    assert!(Instant::now() < deadline, "the replay never waited for a command");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// A replay stands at each tick that takes a command its log does not hold, answering meanwhile, and steps to the
/// values of the same session with every command logged once each is supplied.
#[test]
fn waits_at_its_tick_for_a_command_its_log_does_not_hold() {
  let logged: Watched = Watched::start(Some(log_of_three(false).into()), None);
  let awaiting: Watched = Watched::start(Some(log_of_three(true).into()), None);
  let thread: &GameLoop<TestState> = &awaiting.thread;

  assert_eq!(wait_awaited(thread), "speed");
  assert_eq!(read_tick(thread), 3);
  std::thread::sleep(Duration::from_millis(30));
  assert_eq!(read_tick(thread), 3, "it steps no further without the command");
  assert!(thread.is_replaying());
  // The tick that waits has told nothing of itself yet.
  assert_eq!(awaiting.read().values.len(), 3);

  let speed: LoopAnswer<String> = thread
    .supply(TestCommand::SetSpeed(1.5))
    .recv_timeout(WAIT)
    .expect("the command is answered");

  assert_eq!(
    speed,
    LoopAnswer {
      tick: 3,
      outcome: LoopOutcome::Taken
    }
  );
  assert_eq!(wait_awaited(thread), "four");
  assert_eq!(read_tick(thread), 6);

  thread.supply(TestCommand::Add(4.0));
  wait_past(thread, 12);
  wait_past(&logged.thread, 12);

  assert_eq!(thread.get_snapshots().get_awaited(), None);
  assert_eq!(awaiting.read().values[..12], logged.read().values[..12]);
  assert_eq!(
    awaiting.read().log.len(),
    3,
    "the observer sees each command at its tick"
  );
}

#[test]
fn takes_a_command_supplied_under_a_pause_once_it_is_let_go() {
  let watched: Watched = Watched::start(Some(log_of_three(true).into()), None);

  wait_awaited(&watched.thread);
  assert_eq!(pause_at(&watched.thread, DEVELOPER), 3, "a waiting loop takes a pause");

  let answer: Receiver<LoopAnswer<String>> = watched.thread.supply(TestCommand::Refuse);

  assert_eq!(read_tick(&watched.thread), 3);
  assert_eq!(answer.try_recv(), Err(TryRecvError::Empty));

  // Its one tick takes the command, refused as a logged one is, and the replay goes on to the next it waits for.
  step(&watched.thread, DEVELOPER, 1);
  assert_eq!(
    answer.recv_timeout(WAIT).expect("the command is answered").outcome,
    LoopOutcome::Refused(String::from(TestState::REFUSAL))
  );
  assert_eq!(wait_still(&watched.thread), 4);
  resume(&watched.thread, DEVELOPER);
  assert_eq!(wait_awaited(&watched.thread), "four");
}

#[test]
fn keeps_a_step_over_the_ticks_it_waits_at() {
  let watched: Watched = Watched::start(Some(log_of_three(true).into()), Some(DEVELOPER));

  step(&watched.thread, DEVELOPER, 5);
  wait_awaited(&watched.thread);
  watched.thread.supply(TestCommand::SetSpeed(1.5));

  assert_eq!(wait_still(&watched.thread), 5);
  assert_eq!(
    watched.thread.get_snapshots().get_awaited(),
    None,
    "the next tick is not due"
  );
}

#[test]
fn stops_while_it_waits_for_a_command_and_answers_one_no_replay_waits_for_by_nobody() {
  let thread: GameLoop<TestState> = start_session(LoopSession {
    replay: Some(log_of_three(true).into()),
    ..LoopSession::default()
  });

  wait_awaited(&thread);

  let snapshots = Arc::clone(thread.get_snapshots());

  drop(thread);

  assert_eq!(snapshots.get_status(), LoopStatus::Stopped);
  assert_eq!(snapshots.get_awaited(), None);
  assert_eq!(
    start().supply(TestCommand::Add(1.0)).recv_timeout(WAIT),
    Err(RecvTimeoutError::Disconnected)
  );
}

#[test]
fn faults_where_it_stands_when_a_command_cannot_be_supplied() {
  let thread: GameLoop<TestState> = start_session(LoopSession {
    replay: Some(log_of_three(true).into()),
    ..LoopSession::default()
  });

  wait_awaited(&thread);
  thread.fault(&XrfError::not_found("no such command"));

  assert!(
    matches!(thread.get_snapshots().get_status(), LoopStatus::Faulted { tick: 3, message } if message.contains("no such command"))
  );
  assert!(thread.get_snapshots().get_status().check().is_err());

  let deadline: Instant = Instant::now() + WAIT;

  while thread.snapshot(|_| ()).recv_timeout(WAIT).is_ok() {
    assert!(Instant::now() < deadline, "a faulted loop's thread never ended");
  }
}

#[test]
fn round_trips_after_every_step_before_its_frame_and_observer_see_the_state() {
  let witnessed: Arc<Mutex<Witnessed>> = Arc::new(Mutex::new(Witnessed::default()));
  let ticks: Arc<Mutex<Vec<u64>>> = Arc::new(Mutex::new(Vec::new()));
  let thread: GameLoop<TestState> = start_session(LoopSession {
    observer: Some(Box::new(TestObserver(Arc::clone(&witnessed)))),
    round_trip: Some(Box::new(TestRoundTrip {
      ticks: Arc::clone(&ticks),
      failing_at: None,
    })),
    paused_by: Some(DEVELOPER),
    ..LoopSession::default()
  });

  step(&thread, DEVELOPER, 5);
  wait_still(&thread);

  // Handed each tick a step reached, once, the tick left where it stood.
  assert_eq!(*ticks.lock().expect("the round trip's lock"), vec![1, 2, 3, 4, 5]);
  assert_eq!(read_tick(&thread), 5);
  // What came back at tick 3 is what the observer saw there and what stepped on.
  assert_eq!(witnessed.lock().expect("the observer's lock").values[2], 42.0);
  assert_eq!(
    thread
      .snapshot(|stepper| stepper.get_state().counter.value)
      .recv_timeout(WAIT)
      .expect("the loop answers a snapshot"),
    42.0
  );
}

#[test]
fn faults_at_the_tick_a_round_trip_fails_and_steps_no_further() {
  let ticks: Arc<Mutex<Vec<u64>>> = Arc::new(Mutex::new(Vec::new()));
  let thread: GameLoop<TestState> = start_session(LoopSession {
    round_trip: Some(Box::new(TestRoundTrip {
      ticks: Arc::clone(&ticks),
      failing_at: Some(4),
    })),
    ..LoopSession::default()
  });
  let deadline: Instant = Instant::now() + WAIT;

  let status: LoopStatus = loop {
    let status: LoopStatus = thread.get_snapshots().get_status();

    if status != LoopStatus::Running {
      break status;
    }

    assert!(Instant::now() < deadline, "the loop never faulted");
    std::thread::sleep(Duration::from_millis(1));
  };

  assert!(
    matches!(&status, LoopStatus::Faulted { tick: 4, message } if message.contains("the state did not come back")),
    "{status:?}"
  );
  assert_eq!(*ticks.lock().expect("the round trip's lock"), vec![1, 2, 3, 4]);
}
