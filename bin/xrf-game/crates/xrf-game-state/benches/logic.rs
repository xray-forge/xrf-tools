//! Times a tick of a game in which many creatures each have a state machine that waits for a change of their own.
//!
//! Every creature has a guard, which waits for what its own door does. `all` has a door for each of them, and every one
//! moves each tick; `one` has the first door alone. The time of `all` should grow with the number of creatures and no
//! faster, and that of `one` hardly.
//!
//! Quests started with values of their own run beside each other: `idle` is a tick in which nothing wakes them, `start`
//! one that starts another, which ends on the next.

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_state::fixtures::definition_fixtures::{read_definitions, read_script_definitions};
use xrf_game_state::fixtures::fixture_states::{LEVEL, STEP, record, run_action, state, static_data_mut};
use xrf_game_state::{GameCommand, GameDefinitions, GameState};
use xrf_math::glam::Vec3;

const SUBJECTS: [u32; 3] = [100, 1_000, 3_000];

/// Numbers of started quests, the last near the most that may run.
const QUESTS: [u32; 3] = [10, 100, 1_000];

/// A door that moves each tick, and a guard that is on alert while it is open.
const GUARDED_DOORS: &str = "\
[state_machine.door]
initial = shut
subject = true
states.shut.transitions.opened = { after = 0.01, to = open }
states.open.transitions.closed = { after = 0.01, to = shut }

[state_machine.guard]
initial = calm
subject = true
states.calm.transitions.alarmed = { if = in_state(param.subject, door, open), to = alert }
states.alert.transitions.calmed = { if = in_state(param.subject, door, shut), to = calm }

[rule.posted]
on = death
do = start_state_machine(door, object = event.subject), start_state_machine(guard, object = event.subject)
";

/// A quest that waits for its own amount of a fact, or for its own time to pass.
const PAID_QUESTS: &str = "\
[fact.paid]
type = integer

[quest.collect]
parameters = { price = integer, time = number }
starts.now = { to = wait }
deadline = { after = param.time, to = failed }
rewards.money = param.price
states.wait.transitions.paid = { if = fact.paid >= param.price, to = done }
";

/// Creates a game with `quests` started quests.
fn create_game_of_quests(quests: u32) -> LoopStepper<GameState> {
  let GameDefinitions {
    facts, state_machines, ..
  } = read_script_definitions(PAID_QUESTS);
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.state_machines = state_machines;

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);

  stepper
    .step((0..quests).map(|_| start_quest("1000000")))
    .expect("the quests");

  for _ in 0..10 {
    stepper.step([]).expect("a step");
  }

  stepper
}

/// Returns the command that starts a quest which fails after `time` seconds.
fn start_quest(time: &str) -> GameCommand {
  run_action(
    "start_quest",
    None,
    &[("quest", "collect"), ("values.price", "500"), ("values.time", time)],
  )
}

/// Creates a game with `guards` creatures on guard, the first `doors` of them at doors that move.
fn create_game(guards: u32, doors: u32) -> LoopStepper<GameState> {
  let GameDefinitions {
    facts,
    rules,
    state_machines,
    ..
  } = read_definitions(GUARDED_DOORS);
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  // They keep every definition's name, by which the commands below are checked.
  data.facts = facts;
  data.world_rules = rules;
  data.state_machines = state_machines;

  let subjects: Vec<ObjectId> = (0..guards)
    .map(|index| {
      game
        .world
        .objects
        .create(record(format!("guard_{index}"), "guard", Vec3::ZERO), Some(*LEVEL))
        .expect("an id for the guard")
    })
    .collect();
  let start = |state_machine: &'static str, subjects: &[ObjectId]| -> Vec<GameCommand> {
    subjects
      .iter()
      .map(|subject| run_action("enter_state", Some(*subject), &[("state_machine", state_machine)]))
      .collect()
  };
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);

  stepper
    .step(start("door", &subjects[..doors as usize]))
    .expect("the doors");
  stepper.step(start("guard", &subjects)).expect("the guards");

  // Past the first looks at what each waits for.
  for _ in 0..10 {
    stepper.step([]).expect("a step");
  }

  stepper
}

fn bench_logic(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("logic");

  group.sample_size(20);

  for guards in SUBJECTS {
    for (name, doors) in [("all", guards), ("one", 1)] {
      let mut stepper: LoopStepper<GameState> = create_game(guards, doors);
      let fired: u64 = stepper.get_state().logic_trace.get_stats().fired;

      stepper.step([]).expect("a step");
      assert_eq!(
        stepper.get_state().logic_trace.get_stats().fired - fired,
        u64::from(doors) * 2,
        "each door moves, and its guard with it"
      );

      group.throughput(Throughput::Elements(u64::from(doors)));
      group.bench_function(format!("{name}/{guards}"), |bencher| {
        bencher.iter(|| stepper.step([]).expect("a step"));
      });
    }
  }

  for quests in QUESTS {
    let mut stepper: LoopStepper<GameState> = create_game_of_quests(quests);

    group.throughput(Throughput::Elements(1));
    group.bench_function(format!("idle/{quests}"), |bencher| {
      bencher.iter(|| stepper.step([]).expect("a step"));
    });
    group.bench_function(format!("start/{quests}"), |bencher| {
      bencher.iter(|| stepper.step([start_quest("0.001")]).expect("a step"));
    });
  }

  group.finish();
}

bench_main!(bench_logic);
