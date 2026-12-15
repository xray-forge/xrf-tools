use std::time::{Duration, Instant};

use crate::clock::loop_clock::LoopClock;
use crate::loop_stepper::LoopStepper;
use crate::record::loop_session::LoopSession;
use crate::state::loop_state::LoopState;
use crate::tests::test_state::{TestCommand, TestState};
use crate::thread::game_loop::GameLoop;
use crate::timing::loop_span::LoopSpan;
use crate::timing::loop_spans::LoopSpans;
use crate::timing::loop_tick_times::LoopTickTimes;
use crate::timing::loop_timing::LoopTiming;
use crate::timing::loop_timing_sums::LoopTimingSums;
use crate::timing::loop_timing_window::LoopTimingWindow;
use crate::timing::loop_timings::LoopTimings;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Tenth-of-a-second tick, so a window is ten ticks.
const STEP: Duration = Duration::from_millis(100);

const SPANS: [LoopSpan; 2] = [LoopSpan::new("movement"), LoopSpan::new("alife")];

fn micros(micros: u64) -> Duration {
  Duration::from_micros(micros)
}

/// Creates tick times where every part took `micros` microseconds, starting `late` microseconds after due.
fn tick(micros: u64, late: u64) -> LoopTickTimes {
  LoopTickTimes {
    tick: self::micros(micros),
    step: self::micros(micros),
    spans: vec![self::micros(micros); SPANS.len()],
    frame: self::micros(micros),
    models: self::micros(micros),
    lateness: self::micros(late),
  }
}

fn find(timings: &LoopTimings, name: &str) -> LoopTiming {
  *timings.find(name).expect("a timing by that name")
}

#[test]
fn names_the_loops_spans_around_the_states_before_any_tick() {
  let window: LoopTimingWindow = LoopTimingWindow::new(&SPANS, STEP);
  let timings: &LoopTimings = window.get_timings();
  let names: Vec<&str> = timings.spans.iter().map(|timing| timing.name).collect();

  assert_eq!(names, ["tick", "step", "movement", "alife", "frame", "models"]);
  assert_eq!(timings.lateness, LoopTiming::named("lateness"));
  assert_eq!(timings.window, None);
  assert_eq!(timings.late_ticks, None);
  assert_eq!(timings.step, STEP);
  assert!(
    timings
      .spans
      .iter()
      .all(|timing| timing.last.is_none() && timing.mean.is_none())
  );
}

#[test]
fn keeps_the_latest_at_once_and_the_mean_and_worst_once_a_seconds_window_ends() {
  let mut window: LoopTimingWindow = LoopTimingWindow::new(&SPANS, STEP);

  // Nine ticks of 10 to 90 µs: the latest moves, the window has not ended.
  for index in 1..=9 {
    window.record(&tick(index * 10, 0));
  }

  let running: LoopTiming = find(window.get_timings(), "alife");

  assert_eq!(running.last, Some(micros(90)));
  assert_eq!(running.mean, None, "no window ended yet");
  assert_eq!(window.get_timings().window, None);

  // The tenth ends it: the mean of 10 to 100 is 55, the worst 100.
  window.record(&tick(100, 0));

  let ended: LoopTiming = find(window.get_timings(), "movement");

  assert_eq!(ended.last, Some(micros(100)));
  assert_eq!(ended.mean, Some(micros(55)));
  assert_eq!(ended.worst, Some(micros(100)));
  assert_eq!(window.get_timings().window, Some(10));

  // The next window starts afresh: its figures stand only once it ends, the last window's until then.
  for _ in 0..9 {
    window.record(&tick(20, 0));
  }

  assert_eq!(find(window.get_timings(), "tick").mean, Some(micros(55)));
  assert_eq!(find(window.get_timings(), "tick").last, Some(micros(20)));

  window.record(&tick(20, 0));

  let rolled: LoopTiming = find(window.get_timings(), "tick");

  assert_eq!(rolled.mean, Some(micros(20)));
  assert_eq!(rolled.worst, Some(micros(20)), "the old window's worst does not stay");
}

#[test]
fn counts_the_ticks_that_began_later_than_a_ticks_length() {
  let mut window: LoopTimingWindow = LoopTimingWindow::new(&SPANS, STEP);
  let step: u64 = 100_000;

  // A tick exactly a step late is not counted; one a microsecond past it is.
  for late in [0, 500, step, step + 1, 3 * step, 0, 0, 0, 0, 0] {
    window.record(&tick(10, late));
  }

  let timings: &LoopTimings = window.get_timings();

  assert_eq!(timings.late_ticks, Some(2));
  assert_eq!(timings.lateness.worst, Some(micros(3 * step)));
  assert_eq!(timings.lateness.last, Some(Duration::ZERO));
  assert_eq!(
    timings.lateness.mean,
    Some((micros(500 + step + step + 1 + 3 * step)) / 10)
  );

  for _ in 0..10 {
    window.record(&tick(10, 0));
  }

  assert_eq!(window.get_timings().late_ticks, Some(0), "counted again each window");
}

#[test]
fn makes_a_window_of_a_seconds_ticks_at_least_one() {
  let mut slow: LoopTimingWindow = LoopTimingWindow::new(&SPANS, Duration::from_secs(3));

  slow.record(&tick(10, 0));

  assert_eq!(slow.get_timings().window, Some(1));
}

#[test]
fn sums_timings_over_a_window_its_owner_ends_and_ends_none_with_nothing_recorded() {
  let mut timings: [LoopTiming; 2] = [LoopTiming::named("whole"), LoopTiming::named("part")];
  let mut sums: LoopTimingSums = LoopTimingSums::new(timings.len());

  assert_eq!(sums.end(&mut timings), None, "nothing recorded ends nothing");
  assert_eq!(timings[0], LoopTiming::named("whole"));

  sums.record(&mut timings, [micros(30), micros(10)]);
  sums.record(&mut timings, [micros(90), micros(20)]);
  // A record with a time short leaves the timing it skips as it was.
  sums.record(&mut timings, [micros(60)]);

  assert_eq!(sums.get_count(), 3);
  assert_eq!(timings[0].last, Some(micros(60)));
  assert_eq!(timings[1].last, Some(micros(20)));
  assert_eq!(timings[0].mean, None, "no window ended yet");
  assert_eq!(sums.end(&mut timings), Some(3));
  assert_eq!(timings[0].mean, Some(micros(60)));
  assert_eq!(timings[0].worst, Some(micros(90)));
  assert_eq!(
    timings[1].mean,
    Some(micros(10)),
    "summed over every record of the window"
  );
  assert_eq!(sums.get_count(), 0);

  sums.record(&mut timings, [micros(5), micros(5)]);
  sums.end(&mut timings);

  assert_eq!(
    timings[0].worst,
    Some(micros(5)),
    "the old window's worst does not stay"
  );
}

#[test]
fn times_a_span_only_into_times_it_was_given() {
  let mut times: [Duration; 1] = [Duration::MAX];

  {
    let mut spans: LoopSpans<'_> = LoopSpans::untimed();
    let _timed = spans.time(0);
  }

  assert_eq!(times, [Duration::MAX], "an untimed span writes nothing");

  {
    let mut spans: LoopSpans<'_> = LoopSpans::timed(&mut times);

    drop(spans.time(0));
    // A span past the times given is not timed, and nothing fails.
    drop(spans.time(5));
  }

  assert!(times[0] < Duration::from_secs(1), "{times:?}");
}

#[test]
fn steps_to_the_same_state_timed_or_not() {
  let mut timed: LoopStepper<TestState> = LoopStepper::new(STEP, TestState::default());
  let mut untimed: LoopStepper<TestState> = LoopStepper::new(STEP, TestState::default());
  let mut times: Vec<Duration> = vec![Duration::MAX; TestState::SYSTEMS.len()];

  for value in 0..20 {
    let commands = [TestCommand::Add(value as f32), TestCommand::SetSpeed(0.5)];

    assert_eq!(
      timed
        .step_timed(commands, LoopSpans::timed(&mut times))
        .expect("a step"),
      untimed.step(commands).expect("a step")
    );
  }

  assert_eq!(timed.get_state(), untimed.get_state());
  assert!(times[0] < Duration::MAX, "the counter's step was timed");
}

#[test]
fn publishes_what_its_ticks_cost_beside_its_pace() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<TestState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), TestState::default()),
    clock,
    LoopSession::default(),
  )
  .expect("the thread starts");
  let names: Vec<&str> = game
    .get_snapshots()
    .get_timings()
    .spans
    .iter()
    .map(|timing| timing.name)
    .collect();

  assert_eq!(
    names,
    ["tick", "step", "counter", "frame", "models"],
    "named from the start"
  );

  // A second of ticks at the default rate ends the first window.
  let deadline: Instant = Instant::now() + WAIT;

  while game.get_snapshots().get_timings().window.is_none() {
    assert!(Instant::now() < deadline, "no window ended");
    std::thread::sleep(Duration::from_millis(20));
  }

  let timings: LoopTimings = game.get_snapshots().get_timings();
  let tick: LoopTiming = find(&timings, "tick");
  let counter: LoopTiming = find(&timings, "counter");

  assert_eq!(timings.window, Some(100));
  assert!(timings.late_ticks.is_some() && timings.lateness.worst.is_some());
  assert!(tick.last.is_some() && tick.mean.is_some() && tick.worst.is_some());
  assert!(
    counter.worst <= tick.worst,
    "a span within the tick costs no more than it"
  );
}
