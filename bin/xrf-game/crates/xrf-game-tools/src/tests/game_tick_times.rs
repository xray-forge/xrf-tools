use std::time::Duration;

use xrf_game_loop::{LoopState, LoopTiming, LoopTimings};
use xrf_game_state::GameState;

use crate::tests::fixtures::micros;
use crate::timing::game_tick_times::GameTickTimes;

/// Creates timing `name` with `last`, `mean` and `worst` in microseconds.
fn timing(name: &'static str, last: u64, mean: u64, worst: u64) -> LoopTiming {
  LoopTiming {
    name,
    last: Some(micros(last)),
    mean: Some(micros(mean)),
    worst: Some(micros(worst)),
  }
}

/// Creates tick times after a 100-tick window with two late ticks.
fn measured() -> GameTickTimes {
  GameTickTimes::of(LoopTimings {
    window: Some(100),
    spans: vec![
      timing("tick", 450, 420, 1_300),
      timing("step", 400, 380, 1_200),
      timing("movement", 40, 35, 90),
      timing("physics step", 300, 290, 1_000),
      timing("game time", 1, 1, 3),
      timing("alife", 5, 6, 480),
      timing("frame", 30, 28, 60),
    ],
    lateness: timing("lateness", 700, 650, 12_500),
    late_ticks: Some(2),
    step: Duration::from_millis(10),
  })
}

#[test]
fn says_the_ticks_mean_and_worst_and_the_worst_lateness_in_one_readout_line() {
  assert_eq!(
    measured().create_readout_line(),
    "Loop  0.42 ms · worst  1.30 ms · late 12.50 ms · 2 late"
  );

  let calm: GameTickTimes = GameTickTimes::of(LoopTimings {
    late_ticks: Some(0),
    ..measured().get_timings().clone()
  });

  assert_eq!(
    calm.create_readout_line(),
    "Loop  0.42 ms · worst  1.30 ms · late 12.50 ms",
    "no late count while none was late"
  );
  assert_eq!(
    GameTickTimes::of(LoopTimings::default()).create_readout_line(),
    "Loop     - ms · worst     - ms · late     - ms",
    "a dash in each field before a second of ticks ran, the line as wide"
  );
}

#[test]
fn tabulates_each_span_then_the_lateness_in_milliseconds_and_says_what_the_window_covered() {
  assert_eq!(
    measured().describe(),
    [
      "span          last ms  mean ms  worst ms",
      "tick            0.450    0.420     1.300",
      "step            0.400    0.380     1.200",
      "movement        0.040    0.035     0.090",
      "physics step    0.300    0.290     1.000",
      "game time       0.001    0.001     0.003",
      "alife           0.005    0.006     0.480",
      "frame           0.030    0.028     0.060",
      "lateness        0.700    0.650    12.500",
      "Over the last 100 ticks, 2 began more than a tick (10.0 ms) late",
    ]
  );
  assert_eq!(
    measured().create_table().format_lines(),
    measured().describe()[..9],
    "the panel's table is the command's"
  );
}

#[test]
fn names_each_of_the_games_spans_in_step_order() {
  let names: Vec<&str> = GameState::get_spans().iter().map(|span| span.get_name()).collect();

  assert_eq!(
    names,
    [
      "intake",
      "patrol",
      "formation",
      "crowd",
      "give way",
      "attack",
      "path",
      "intent",
      "interact",
      "obstacles",
      "knockdowns",
      "movement",
      "weapons",
      "ballistics",
      "effects",
      "uses",
      "health",
      "knockback",
      "stagger",
      "death",
      "vitals",
      "sound",
      "physics step",
      "game time",
      "alife",
      "read ahead",
      "animation",
      "body",
      "script update",
      "perceive",
      "publish"
    ]
  );
}
