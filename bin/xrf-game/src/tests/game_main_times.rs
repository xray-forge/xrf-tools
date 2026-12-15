use std::time::{Duration, Instant};

use xrf_game_loop::LoopTiming;
use xrf_game_overlay::OverlayBuildTimes;

use crate::run::timing::game_main_lap::GameMainLap;
use crate::run::timing::game_main_part::GameMainPart;
use crate::run::timing::game_main_times::GameMainTimes;
use crate::run::timing::game_main_window::GameMainWindow;
use crate::tests::fixtures::micros;
use crate::tools::timing::game_main_times_text::GameMainTimesText;

fn millis(millis: u64) -> Duration {
  Duration::from_millis(millis)
}

#[test]
fn keeps_the_latest_at_once_and_ends_a_window_by_the_clock_with_how_often_a_second() {
  let mut window: GameMainWindow = GameMainWindow::new(&["work", "part"]);
  let start: Instant = Instant::now();

  // Records every 250 ms: the first begins the window, the fifth, a second on, ends it.
  for (at, work) in [0, 250, 500, 750].into_iter().zip([10, 20, 30, 40]) {
    window.record(start + millis(at), [micros(work), micros(1)]);
  }

  let running: &LoopTiming = &window.get_timings()[0];

  assert_eq!(running.last, Some(micros(40)));
  assert_eq!(running.mean, None, "no window ended yet");
  assert_eq!(window.get_per_second(), None);

  window.record(start + millis(1_000), [micros(100), micros(1)]);

  let ended: &LoopTiming = &window.get_timings()[0];

  assert_eq!(ended.mean, Some(micros(40)), "the mean of 10, 20, 30, 40 and 100");
  assert_eq!(ended.worst, Some(micros(100)));
  assert_eq!(
    window.get_per_second(),
    Some(5.0),
    "the first window counts the record that began it"
  );

  // The next window holds what came after the last one's end: one record, a second on, ends it.
  window.record(start + millis(2_000), [micros(5), micros(1)]);

  assert_eq!(window.get_timings()[0].mean, Some(micros(5)));
  assert_eq!(window.get_per_second(), Some(1.0));

  // Within the next, the latest moves and the last window's figures stand.
  window.record(start + millis(2_500), [micros(7), micros(1)]);

  assert_eq!(window.get_timings()[0].last, Some(micros(7)));
  assert_eq!(window.get_timings()[0].mean, Some(micros(5)));
}

#[test]
fn rates_a_window_left_long_by_the_whole_time_it_ran() {
  let mut window: GameMainWindow = GameMainWindow::new(&["work"]);
  let start: Instant = Instant::now();

  window.record(start, [micros(1)]);
  window.record(start + millis(4_000), [micros(1)]);

  assert_eq!(window.get_per_second(), Some(0.5), "two records over four seconds");
}

#[test]
fn times_an_iteration_with_its_wait_left_out_and_each_part_apart() {
  let began: Instant = Instant::now();
  let mut lap: GameMainLap = GameMainLap::begin(began);

  lap.pass();
  std::thread::sleep(millis(20));
  lap.end_wait();

  for part in GameMainPart::ALL {
    lap.end(part);
  }

  let whole: Duration = lap.get_at().duration_since(began);

  assert!(whole >= millis(20), "{whole:?}");
  assert!(
    lap.get_work() + millis(20) <= whole,
    "the wait is left out: {:?}",
    lap.get_work()
  );
  assert!(
    lap.get_parts().iter().sum::<Duration>() <= lap.get_work(),
    "the parts within the work"
  );

  let ended: Instant = lap.get_at();

  lap.restart();

  assert_eq!(
    lap.get_at(),
    ended,
    "the next iteration begins where this one ended, reading no clock"
  );
  assert_eq!(lap.get_work(), Duration::ZERO);
  assert!(lap.get_parts().iter().all(Duration::is_zero));
}

/// Creates main thread times over a whole window: a 400 µs iteration with 50 µs parts and a 900 µs build (game side
/// 300, egui run 450, tessellation 120), each recorded at a start and a second later.
fn measured() -> GameMainTimes {
  let mut iterations: GameMainWindow = GameMainWindow::new(&GameMainTimes::ITERATION_NAMES);
  let mut builds: GameMainWindow = GameMainWindow::new(&GameMainTimes::BUILD_NAMES);
  let start: Instant = Instant::now();

  for at in [start, start + GameMainWindow::LENGTH] {
    iterations.record(
      at,
      std::iter::once(micros(400)).chain([micros(50); GameMainPart::ALL.len()]),
    );
    builds.record(at, [micros(900), micros(300), micros(450), micros(120)]);
  }

  GameMainTimes::of(iterations, builds)
}

#[test]
fn records_a_build_by_its_whole_time_the_games_side_and_the_layers_own_parts() {
  let mut times: GameMainTimes = GameMainTimes::default();
  let began: Instant = Instant::now();

  times.record_build(
    began,
    micros(300),
    OverlayBuildTimes {
      run: micros(450),
      tessellation: micros(120),
    },
  );

  let builds: Vec<Option<Duration>> = times.get_builds().iter().map(|timing| timing.last).collect();

  assert!(builds[0].is_some_and(|whole| whole <= began.elapsed()), "{builds:?}");
  assert_eq!(builds[1..], [Some(micros(300)), Some(micros(450)), Some(micros(120))]);
  assert_eq!(times.get_builds_per_second(), None, "no second of builds yet");
}

#[test]
fn says_the_iterations_mean_and_worst_the_builds_mean_and_the_wakeups_in_one_readout_line() {
  assert_eq!(
    GameMainTimesText::create_readout_line(&measured()),
    "Main  0.40 ms · worst  0.40 ms · build  0.90 ms ·    2 wakeups/s"
  );
  assert_eq!(
    GameMainTimesText::create_readout_line(&GameMainTimes::default()),
    "Main     - ms · worst     - ms · build     - ms ·    - wakeups/s",
    "a dash in each field before a second ran, the line as wide"
  );
}

#[test]
fn tabulates_the_iteration_and_the_build_by_part_and_says_what_the_window_covered() {
  assert_eq!(
    GameMainTimesText::describe(&measured()),
    [
      "part           last ms  mean ms  worst ms  per s",
      "iteration        0.400    0.400     0.400      2",
      "events           0.050    0.050     0.050",
      "flow             0.050    0.050     0.050",
      "console          0.050    0.050     0.050",
      "layers update    0.050    0.050     0.050",
      "draw             0.050    0.050     0.050",
      "build            0.900    0.900     0.900      2",
      "game side        0.300    0.300     0.300",
      "egui run         0.450    0.450     0.450",
      "tessellation     0.120    0.120     0.120",
      "Over the last second; an iteration's time leaves out its wait for events",
    ]
  );
  assert_eq!(
    GameMainTimesText::create_table(&measured()).format_lines(),
    GameMainTimesText::describe(&measured())[..11],
    "the panel's table is the command's"
  );
}
