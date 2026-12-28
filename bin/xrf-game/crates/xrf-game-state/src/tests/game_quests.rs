//! Whole quests, written as an author would and played to each of their ends, with a save and a load on the way.

use std::time::Duration;

use xrf_game_facts::{FactValue, FactValues};
use xrf_game_loop::LoopStepper;
use xrf_game_serialization::StateReadNote;

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{state, static_data_mut, world_command};
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_emit_event_command::GameEmitEventCommand;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

const TICK: Duration = Duration::from_millis(10);

/// Two people want one thing, as Beard and Sultan do in Zaton: the player promises it to one, and may cross them.
const COMPASS: &str = "\
[fact.compass.sultan]
type = entity

[fact.compass.barman]
type = entity

[fact.compass.sold]

[fact.compass.stalkers]
type = integer

[fact.compass.bandits]
type = integer

[event.compass.promised]
roles = receiver

[event.compass.refused]
roles = receiver

[event.compass.given]
roles = receiver

[state_machine.compass]
initial = asked
autostart = true
transitions.sultan_died = { when.event = death, if = subject == compass.sultan, to = lost }
transitions.barman_died = { when.event = death, if = subject == compass.barman, to = lost }

[state_machine.compass.states]
asked.transitions.for_barman = { when.event = compass.promised, if = receiver == compass.barman, to = for_barman }
asked.transitions.for_sultan = { when.event = compass.promised, if = receiver == compass.sultan, to = for_sultan }
for_barman.transitions.given = { when.event = compass.given, if = receiver == compass.barman, to = barman_has_it }
for_barman.transitions.refused = { when.event = compass.refused, to = asked }
for_barman.transitions.sold = { if = compass.sold, to = broken }
for_sultan.transitions.given = { when.event = compass.given, if = receiver == compass.sultan, to = sultan_has_it }
for_sultan.transitions.crossed = { when.event = compass.given, if = receiver == compass.barman, to = barman_has_it }
for_sultan.transitions.refused = { when.event = compass.refused, to = broken }
barman_has_it.enter.1 = { action = add_fact, fact = compass.stalkers, amount = 200 }
barman_has_it.enter.2 = { action = add_fact, fact = compass.bandits, amount = -250 }
barman_has_it.final = true
sultan_has_it.enter.1 = { action = add_fact, fact = compass.bandits, amount = 500 }
sultan_has_it.enter.2 = { action = add_fact, fact = compass.stalkers, amount = -100 }
sultan_has_it.final = true
broken.final = true
lost.final = true

[rule.compass.told]
when.event = item_added
do.1 = { action = emit_event, event = compass.promised, roles.receiver = compass.barman }
do.2 = { action = emit_event, event = compass.given, roles.receiver = compass.barman }

[rule.compass.turned_away]
when.event = item_removed
do.1 = { action = emit_event, event = compass.refused, roles.receiver = compass.barman }
";

/// Guards who each behave on their own by one definition, and help that comes at the third alarm of them all.
const CAMP: &str = "\
[fact.camp.alarms]
type = integer

[state_machine.camp.guard]
initial = calm
subject = true
states.calm.transitions.alarmed = { when.event = hit, to = alarmed }
states.alarmed.enter.1 = { action = add_fact, fact = camp.alarms }
states.alarmed.transitions.calm = { when.after = 0.05, to = calm }
states.dead.final = true
transitions.died = { when.event = death, to = dead }

[state_machine.camp.help]
initial = resting
autostart = true
states.resting.transitions.called = { if = camp.alarms >= 3, to = coming }
states.coming.transitions.arrived = { when.after = 0.1, to = there }
states.there.final = true

[rule.camp.posted]
when.event = item_added
do.1 = { action = start_state_machine, state_machine = camp.guard, entity = subject }
";

/// Five medkits brought within a time, a reward paid once, and a second quest that follows from how the first ended.
const MEDIC: &str = "\
[fact.medic]
type = entity

[fact.medic.brought]
type = integer

[fact.medic.money]
type = integer

[event.medic.raid_over]

[state_machine.medic.supplies]
initial = collecting
autostart = true
transitions.medic_died = { when.event = death, if = subject == medic, to = failed, priority = 1 }
states.collecting.transitions.enough = { if = medic.brought >= 5, to = done }
states.collecting.transitions.late = { when.after = 0.3, to = failed }
states.done.enter.1 = { action = add_fact, fact = medic.money, amount = 3000 }
states.done.final = true
states.failed.final = true

[rule.medic.brings]
when.event = item_added
if = subject == medic and in_state(medic.supplies, collecting) and medic.brought < 5
do.1 = { action = add_fact, fact = medic.brought }

[state_machine.medic.after]
initial = waiting
autostart = true
states.waiting.transitions.thanks = { if = in_state(medic.supplies, done), to = friends }
states.waiting.transitions.blame = { if = in_state(medic.supplies, failed), to = revenge }
states.friends.transitions.helped = { when.event = medic.raid_over, to = paid }
states.revenge.transitions.settled = { when.event = medic.raid_over, to = even }
states.paid.enter.1 = { action = add_fact, fact = medic.money, amount = 1000 }
states.paid.final = true
states.even.final = true

[rule.medic.raid]
when.event = item_removed
do.1 = { action = emit_event, event = medic.raid_over }
";

/// Game that plays one quest, whose people are objects of the fixture game.
struct QuestPlay {
  definitions: &'static str,
  stepper: LoopStepper<GameState>,
}

impl QuestPlay {
  const SULTAN: u64 = 3;
  const BARMAN: u64 = 7;

  /// Starts a game with `definitions`, whose entity facts `people` fill.
  fn start(definitions: &'static str, people: &[(&str, u64)]) -> Self {
    let mut play: Self = Self {
      definitions,
      stepper: LoopStepper::new(TICK, Self::open(definitions)),
    };

    for (fact, person) in people {
      play.set(fact, &format!("{person}"));
    }

    play.step(2);

    play
  }

  fn open(definitions: &str) -> GameState {
    let GameDefinitions {
      facts,
      events,
      rules,
      state_machines,
      ..
    } = read_definitions(definitions);
    let mut game: GameState = state();
    let data = static_data_mut(&mut game);

    data.facts = facts;
    data.events = events;
    data.world_rules = rules;
    data.state_machines = state_machines;

    game
  }

  fn step(&mut self, ticks: usize) {
    for _ in 0..ticks {
      self.stepper.step([]).expect("a step");
    }
  }

  fn set(&mut self, fact: &str, value: &str) {
    let command = world_command(GameWorldCommand::SetFact {
      fact: String::from(fact),
      value: Some(String::from(value)),
    });

    self.stepper.step([command]).expect("a step");
  }

  /// Emits `event` about `entity` in its `role`, and lets the quest answer.
  fn emit(&mut self, event: &str, role: &str, entity: u64) {
    let command = world_command(GameWorldCommand::EmitEvent(GameEmitEventCommand {
      event: String::from(event),
      roles: [(String::from(role), entity)].into_iter().collect(),
    }));

    self.stepper.step([command]).expect("a step");
    self.step(2);
  }

  /// Saves the game and goes on in one that loads it, which must be the same.
  fn save_and_load(&mut self) {
    let game: &GameState = self.stepper.get_state();
    let tick: u64 = self.stepper.get_time().tick;
    let body: Vec<u8> = game
      .take_saved()
      .encode(&game.static_data.get_state_keys())
      .expect("a save");
    let mut loaded: GameState = Self::open(self.definitions);
    let (saved, notes): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(&body).expect("read");

    assert!(notes.is_empty(), "{notes:?}");
    loaded.load_saved(saved).expect("loaded");
    assert_eq!(GameStateDigest::of(tick, &loaded), GameStateDigest::of(tick, game));

    self
      .stepper
      .restore(tick, |game| {
        *game = loaded;

        Ok(())
      })
      .expect("the loaded game");
  }

  /// Returns the states of the state machine `name`, one for each entity it runs for.
  fn list_states(&self, name: &str) -> Vec<&str> {
    let game: &GameState = self.stepper.get_state();
    let id = game.static_data.state_machines.find(name).expect("a state machine");

    game
      .progress
      .state_machines
      .list_instances(id)
      .iter()
      .map(|row| row.state.as_str())
      .collect()
  }

  fn count(&self, fact: &str) -> i32 {
    let game: &GameState = self.stepper.get_state();
    let facts = &game.static_data.facts;

    match FactValues::new(facts, &game.progress.facts).get(facts.find(fact).expect("a fact")) {
      Some(FactValue::Integer(count)) => *count,
      other => panic!("{fact} counts nothing: {other:?}"),
    }
  }
}

#[test]
fn a_promise_is_kept_crossed_broken_or_outlived() {
  const SULTAN: (&str, u64) = ("receiver", QuestPlay::SULTAN);
  const BARMAN: (&str, u64) = ("receiver", QuestPlay::BARMAN);

  for (told, state, stalkers, bandits) in [
    (
      vec![("compass.promised", SULTAN), ("compass.given", SULTAN)],
      "sultan_has_it",
      -100,
      500,
    ),
    (
      vec![("compass.promised", SULTAN), ("compass.given", BARMAN)],
      "barman_has_it",
      200,
      -250,
    ),
    (
      vec![
        ("compass.promised", BARMAN),
        ("compass.refused", BARMAN),
        ("compass.promised", BARMAN),
        ("compass.given", BARMAN),
      ],
      "barman_has_it",
      200,
      -250,
    ),
    (
      vec![("compass.promised", SULTAN), ("compass.refused", SULTAN)],
      "broken",
      0,
      0,
    ),
    (
      vec![("compass.promised", SULTAN), ("death", ("subject", QuestPlay::SULTAN))],
      "lost",
      0,
      0,
    ),
    // One event of an action promises it and another gives it, both on one tick.
    (
      vec![("item_added", ("subject", QuestPlay::BARMAN))],
      "barman_has_it",
      200,
      -250,
    ),
  ] {
    let mut play: QuestPlay = QuestPlay::start(
      COMPASS,
      &[
        ("compass.sultan", QuestPlay::SULTAN),
        ("compass.barman", QuestPlay::BARMAN),
      ],
    );

    for (event, (role, entity)) in &told {
      play.emit(event, role, *entity);
      play.save_and_load();
    }

    assert_eq!(play.list_states("compass"), [state], "{told:?}");
    assert_eq!(play.count("compass.stalkers"), stalkers, "{told:?}");
    assert_eq!(play.count("compass.bandits"), bandits, "{told:?}");
  }

  let mut play: QuestPlay = QuestPlay::start(COMPASS, &[("compass.barman", QuestPlay::BARMAN)]);

  play.emit("compass.promised", "receiver", QuestPlay::BARMAN);
  play.set("compass.sold", "true");
  play.step(2);
  assert_eq!(play.list_states("compass"), ["broken"]);
}

#[test]
fn guards_calm_down_one_by_one_and_the_third_alarm_of_the_camp_calls_help() {
  let mut play: QuestPlay = QuestPlay::start(CAMP, &[]);

  for guard in [3, 7] {
    play.emit("item_added", "subject", guard);
  }

  play.emit("hit", "subject", 3);
  assert_eq!(play.list_states("camp.guard"), ["alarmed", "calm"]);
  // A guard alarmed already raises no second alarm.
  play.emit("hit", "subject", 3);
  assert_eq!(play.count("camp.alarms"), 1);
  play.save_and_load();
  play.step(5);
  assert_eq!(play.list_states("camp.guard"), ["calm", "calm"]);

  play.emit("hit", "subject", 7);
  play.emit("death", "subject", 7);
  assert_eq!(play.list_states("camp.help"), ["resting"]);
  play.emit("hit", "subject", 3);
  assert_eq!(play.list_states("camp.guard"), ["alarmed", "dead"]);
  assert_eq!(play.list_states("camp.help"), ["coming"]);
  play.save_and_load();
  play.step(12);
  assert_eq!(play.list_states("camp.help"), ["there"]);
}

#[test]
fn a_quest_pays_once_or_runs_out_of_time_and_the_next_follows_from_its_end() {
  let start = || QuestPlay::start(MEDIC, &[("medic", 7)]);
  let mut paid: QuestPlay = start();

  // The last two come after the quest took its fifth.
  for _ in 0..7 {
    paid.emit("item_added", "subject", 7);
    paid.save_and_load();
  }

  assert_eq!(paid.count("medic.brought"), 5);
  assert_eq!(paid.count("medic.money"), 3000);
  paid.emit("item_removed", "subject", 7);
  assert_eq!(paid.list_states("medic.after"), ["paid"]);
  assert_eq!(paid.count("medic.money"), 4000);

  let mut late: QuestPlay = start();

  late.emit("item_added", "subject", 7);
  late.save_and_load();
  late.step(30);
  assert_eq!(late.list_states("medic.supplies"), ["failed"]);
  late.emit("item_removed", "subject", 7);
  assert_eq!(late.list_states("medic.after"), ["even"]);
  assert_eq!(late.count("medic.money"), 0);

  let mut lost: QuestPlay = start();

  lost.emit("death", "subject", 3);
  assert_eq!(lost.list_states("medic.supplies"), ["collecting"]);
  lost.emit("death", "subject", 7);
  assert_eq!(lost.list_states("medic.after"), ["revenge"]);
}
