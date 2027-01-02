//! Whole quests, written as an author would and played to each of their ends, with a save and a load on the way.

use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_facts::{FactValue, FactValues};
use xrf_game_loop::{LoopSpans, LoopStepper};
use xrf_game_script::WorldStateMachines;
use xrf_game_serialization::{StateKeyChanges, StateReadNote};

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{emit_event, player_id, run_action, set_fact, state, static_data_mut};
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

const TICK: Duration = Duration::from_millis(10);

/// Two people want one thing, as Beard and Sultan do in Zaton: the player promises it to one, and may cross them.
const COMPASS: &str = "\
[fact.compass.sultan]
type = object

[fact.compass.barman]
type = object

[fact.compass.sold]

[fact.compass.stalkers]
type = integer

[fact.compass.bandits]
type = integer

[event.compass.promised]
fields.receiver = object

[event.compass.refused]
fields.receiver = object

[event.compass.given]
fields.receiver = object

[state_machine.compass]
initial = asked
autostart = true
transitions.sultan_died = { on = death, if = event.subject == fact.compass.sultan, to = lost }
transitions.barman_died = { on = death, if = event.subject == fact.compass.barman, to = lost }

[state_machine.compass.states]
asked.transitions.for_barman = { on = compass.promised, if = event.receiver == fact.compass.barman, to = for_barman }
asked.transitions.for_sultan = { on = compass.promised, if = event.receiver == fact.compass.sultan, to = for_sultan }
for_barman.transitions.given = { on = compass.given, if = event.receiver == fact.compass.barman, to = barman_has_it }
for_barman.transitions.refused = { on = compass.refused, to = asked }
for_barman.transitions.sold = { if = fact.compass.sold, to = broken }
for_sultan.transitions.given = { on = compass.given, if = event.receiver == fact.compass.sultan, to = sultan_has_it }
for_sultan.transitions.crossed = { on = compass.given, if = event.receiver == fact.compass.barman, to = barman_has_it }
for_sultan.transitions.refused = { on = compass.refused, to = broken }
barman_has_it.enter = add_fact(compass.stalkers, 200), add_fact(compass.bandits, -250)
barman_has_it.final = true
sultan_has_it.enter = add_fact(compass.bandits, 500), add_fact(compass.stalkers, -100)
sultan_has_it.final = true
broken.final = true
lost.final = true

[rule.compass.told]
on = item_added
do = emit_event(compass.promised, receiver = fact.compass.barman), emit_event(compass.given, receiver = fact.compass.barman)

[rule.compass.turned_away]
on = item_removed
do = emit_event(compass.refused, receiver = fact.compass.barman)
";

/// Guards who each behave on their own by one definition, and help that comes at the third alarm of them all.
const CAMP: &str = "\
[fact.camp.alarms]
type = integer

[state_machine.camp.guard]
initial = calm
subject = true
states.calm.transitions.alarmed = { on = hit, to = alarmed }
states.alarmed.enter = increment_fact(camp.alarms)
states.alarmed.transitions.calm = { after = 0.05, to = calm }
states.dead.final = true
transitions.died = { on = death, to = dead }

[state_machine.camp.help]
initial = resting
autostart = true
states.resting.transitions.called = { if = fact.camp.alarms >= 3, to = coming }
states.coming.transitions.arrived = { after = 0.1, to = there }
states.there.final = true

[rule.camp.posted]
on = item_added
do = start_state_machine(camp.guard, object = event.subject)
";

/// Five medkits brought within a time, a reward paid once, and a second quest that follows from how the first ended.
const MEDIC: &str = "\
[fact.medic]
type = object

[fact.medic.brought]
type = integer

[fact.medic.money]
type = integer

[event.medic.raid_over]

[state_machine.medic.supplies]
initial = collecting
autostart = true
transitions.medic_died = { on = death, if = event.subject == fact.medic, to = failed, priority = 1 }
states.collecting.transitions.enough = { if = fact.medic.brought >= 5, to = done }
states.collecting.transitions.late = { after = 0.3, to = failed }
states.done.enter = add_fact(medic.money, 3000)
states.done.final = true
states.failed.final = true

[rule.medic.brings]
on = item_added
if = event.subject == fact.medic and in_state(medic.supplies, collecting) and fact.medic.brought < 5
do = increment_fact(medic.brought)

[state_machine.medic.after]
initial = waiting
autostart = true
states.waiting.transitions.thanks = { if = in_state(medic.supplies, done), to = friends }
states.waiting.transitions.blame = { if = in_state(medic.supplies, failed), to = revenge }
states.friends.transitions.helped = { on = medic.raid_over, to = paid }
states.revenge.transitions.settled = { on = medic.raid_over, to = even }
states.paid.enter = add_fact(medic.money, 1000)
states.paid.final = true
states.even.final = true

[rule.medic.raid]
on = item_removed
do = emit_event(medic.raid_over)
";

/// A quest as its own kind: two ways in, a theft on the way, and a bonus that waits for its end.
const FETCH: &str = "\
[fact.fetch.asked]

[fact.fetch.stolen]

[fact.fetch.entered]
type = integer

[fact.fetch.paid]
type = integer

[fact.fetch.bonus]
type = integer

[event.fetch.brought]

[event.fetch.scandal]

[quest.fetch]
starts.asked = { if = fact.fetch.asked, to = search }
starts.found = { on = item_added, to = bring }
transitions.scandal = { on = fetch.scandal, to = failed }

[quest.fetch.states]
search.enter = increment_fact(fetch.entered)
search.transitions.found = { on = item_added, to = bring }
bring.transitions.stolen = { if = fact.fetch.stolen, to = search, do = set_fact(fetch.stolen, false) }
bring.transitions.brought = { on = fetch.brought, to = done }
done.enter = add_fact(fetch.paid, 500)

[rule.fetch.bonus]
if = has_ended(fetch, done)
once = true
do = increment_fact(fetch.bonus)

[rule.fetch.brought]
on = item_removed
do = emit_event(fetch.brought)

[rule.fetch.scandal]
on = death
do = emit_event(fetch.scandal)
";

/// A quest with two objectives, one that lasts and one that an event completes, and a way to lose them both.
macro_rules! place {
  ($objectives:literal) => {
    concat!(
      "\
[fact.place.asked]

[fact.place.first]

[fact.place.third]

[fact.place.entered]
type = integer

[quest.place]
starts.asked = { if = fact.place.asked, to = place }

[quest.place.states]
place.enter = increment_fact(place.entered)
place.next = report
place.transitions.robbed = { on = death, to = robbed }
robbed.transitions.recovered = { on = item_removed, to = place }
report.target = object.zat_guide
report.transitions.told = { on = item_removed, to = done }
",
      $objectives
    )
  };
}

const PLACE: &str = place!(
  "\
place.objectives.first = { target = object.zat_first, done = { if = fact.place.first } }
place.objectives.second = { done = { on = item_added } }

[rule.place.third]
if = fact.place.third
do = set_fact(place.first)
"
);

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
      items,
      creatures,
      ..
    } = read_definitions(definitions);
    let mut game: GameState = state();
    let data = static_data_mut(&mut game);

    data.facts = facts;
    data.events = events;
    data.world_rules = rules;
    data.state_machines = state_machines;
    data.items = items;
    data.inventory.loadouts = creatures.loadouts;

    game
  }

  fn step(&mut self, ticks: usize) {
    for _ in 0..ticks {
      self.stepper.step([]).expect("a step");
    }
  }

  fn set(&mut self, fact: &str, value: &str) {
    self.stepper.step([set_fact(fact, Some(value))]).expect("a step");
  }

  /// Emits `event` about `entity` in its field `field`, and lets the quest answer.
  fn emit(&mut self, event: &str, field: &str, entity: u64) {
    self
      .stepper
      .step([emit_event(event, [(field, entity)])])
      .expect("a step");
    self.step(2);
  }

  /// Puts the quest `name` in `state`.
  fn set_state(&mut self, name: &str, state: &str) {
    self
      .stepper
      .step([run_action(
        "enter_state",
        None,
        &[("state_machine", name), ("state", state)],
      )])
      .expect("a step");
    self.step(2);
  }

  /// Saves the game and goes on in one that has `definitions` instead. Returns what the load told.
  fn load_into(&mut self, definitions: &'static str) -> Vec<String> {
    self.load_changed_into(definitions, |body| body)
  }

  /// As [`Self::load_into`], from a save that does not tell when its quests started.
  fn load_older_into(&mut self, definitions: &'static str) -> Vec<String> {
    self.load_changed_into(definitions, |mut body| {
      let mut is_found: bool = false;

      // A field of another name is skipped, and the one it was takes its default.
      while let Some(at) = body.windows(7).position(|name| name == b"started") {
        body[at..at + 7].copy_from_slice(b"unknown");
        is_found = true;
      }

      assert!(is_found, "a save names its fields");

      body
    })
  }

  fn load_changed_into(&mut self, definitions: &'static str, change: impl Fn(Vec<u8>) -> Vec<u8>) -> Vec<String> {
    let game: &GameState = self.stepper.get_state();
    let tick: u64 = self.stepper.get_time().tick;
    let body: Vec<u8> = game
      .take_saved()
      .encode(&game.static_data.get_state_keys())
      .expect("a save");
    let body: Vec<u8> = change(body);
    let mut loaded: GameState = Self::open(definitions);
    let (mut saved, _): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(&body).expect("read");
    let mut changes: StateKeyChanges = StateKeyChanges::default();

    changes.add(
      loaded.static_data.state_machines.get_key_space().get_space(),
      loaded
        .static_data
        .state_machines
        .iter()
        .map(|(_, changed)| changed.name.clone()),
    );

    let told: Vec<String> = saved.reconcile(&loaded, &changes);

    loaded.load_saved(saved).expect("loaded");
    self.definitions = definitions;
    self
      .stepper
      .restore(tick, |game| {
        *game = loaded;

        Ok(())
      })
      .expect("the loaded game");
    self.step(2);

    told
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

  /// Returns the objectives that the quest `name` has done in its state.
  fn list_done(&self, name: &str) -> Vec<&str> {
    let game: &GameState = self.stepper.get_state();
    let id = game.static_data.state_machines.find(name).expect("a quest");

    game
      .progress
      .state_machines
      .list_instances(id)
      .iter()
      .flat_map(|row| row.done_objectives.iter().map(String::as_str))
      .collect()
  }

  /// Returns the money of the player and the entities of the items that it has.
  fn list_had(&self) -> (u32, Vec<&str>) {
    let game: &GameState = self.stepper.get_state();
    let objects = &game.world.objects;
    let items: Vec<&str> = objects
      .get_children(player_id())
      .iter()
      .filter_map(|id| objects.get_entity(*id))
      .map(|entity| entity.as_str())
      .collect();

    (game.get_inventory().get_money(player_id()), items)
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

    for (event, (field, entity)) in &told {
      play.emit(event, field, *entity);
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

#[test]
fn a_quest_waits_for_a_start_and_pays_once_at_its_end() {
  let mut play: QuestPlay = QuestPlay::start(FETCH, &[]);

  play.emit("death", "subject", 7);
  assert_eq!(
    play.list_states("fetch"),
    ["waiting"],
    "it cannot fail before it starts"
  );

  play.set("fetch.asked", "true");
  play.step(2);
  play.save_and_load();
  assert_eq!(play.list_states("fetch"), ["search"]);

  play.emit("item_added", "subject", 7);
  play.set("fetch.stolen", "true");
  play.step(2);
  assert_eq!(play.list_states("fetch"), ["search"], "it is stolen");
  assert_eq!(play.count("fetch.entered"), 2);

  play.emit("item_added", "subject", 7);
  play.save_and_load();
  play.emit("item_removed", "subject", 7);
  play.step(2);

  for _ in 0..2 {
    assert_eq!(play.list_states("fetch"), ["done"]);
    assert_eq!((play.count("fetch.paid"), play.count("fetch.bonus")), (500, 1));
    play.save_and_load();
    play.emit("death", "subject", 7);
    play.emit("item_added", "subject", 7);
  }
}

#[test]
fn a_quest_is_entered_by_what_happened_before_it_was_offered() {
  let mut play: QuestPlay = QuestPlay::start(FETCH, &[]);

  play.emit("item_added", "subject", 7);
  assert_eq!(play.list_states("fetch"), ["bring"]);
  play.emit("death", "subject", 7);
  play.step(2);
  assert_eq!(play.list_states("fetch"), ["failed"]);
  assert_eq!((play.count("fetch.paid"), play.count("fetch.bonus")), (0, 0));
}

#[test]
fn a_quest_whose_state_is_gone_goes_on_where_it_is_told_or_is_cancelled_for_good() {
  /// `search` is `look` now.
  const RENAMED: &str = "\
[fact.fetch.asked]

[fact.fetch.cancelled]
type = integer

[quest.fetch]
starts.asked = { if = fact.fetch.asked, to = look }
former.search = look

[quest.fetch.states]
look.transitions.found = { on = item_added, to = done }
look.transitions.refused = { on = death, to = cancelled }
cancelled.enter = increment_fact(fetch.cancelled)

[rule.fetch.gone]
if = has_ended(fetch, cancelled)
do = set_fact(fetch.asked, false)
";
  const FORGOTTEN: &str = "\
[fact.fetch.asked]

[fact.fetch.cancelled]
type = integer

[quest.fetch]
starts.asked = { if = fact.fetch.asked, to = look }

[quest.fetch.states]
look.transitions.found = { on = item_added, to = done }
look.transitions.refused = { on = death, to = cancelled }
cancelled.enter = increment_fact(fetch.cancelled)

[rule.fetch.gone]
if = has_ended(fetch, cancelled)
do = set_fact(fetch.asked, false)
";
  let search = || -> QuestPlay {
    let mut play: QuestPlay = QuestPlay::start(FETCH, &[]);

    play.set("fetch.asked", "true");
    play.step(2);

    play
  };
  let mut renamed: QuestPlay = search();

  assert_eq!(renamed.load_into(RENAMED), Vec::<String>::new());
  assert_eq!(renamed.list_states("fetch"), ["look"]);
  renamed.emit("item_added", "subject", 7);
  assert_eq!(renamed.list_states("fetch"), ["done"]);

  let mut forgotten: QuestPlay = search();

  assert_eq!(
    forgotten.load_into(FORGOTTEN),
    ["Quest 'fetch' is cancelled: it has no state 'search' any more"]
  );
  assert_eq!(
    forgotten.list_states("fetch"),
    ["cancelled"],
    "it does not start again, though what starts it holds"
  );
  assert_eq!(forgotten.count("fetch.cancelled"), 0, "a load runs no action");
}

#[test]
fn a_mod_ends_a_quest_from_outside_and_nothing_moves_it_after() {
  const ENDED: &str = "\
[fact.fetch.asked]

[fact.fetch.entered]
type = integer

[quest.fetch]
starts.asked = { if = fact.fetch.asked, to = search }

[quest.fetch.states]
search.transitions.found = { on = item_added, to = done }
done.enter = increment_fact(fetch.entered)

[rule.fetch.refused]
on = death
do = enter_state(fetch, cancelled)

[rule.fetch.late]
on = item_removed
do = enter_state(fetch, search)
";
  let mut play: QuestPlay = QuestPlay::start(ENDED, &[]);

  play.set("fetch.asked", "true");
  play.step(2);

  // It is asked to leave in the tick in which it is done.
  play
    .stepper
    .step([
      emit_event("item_added", [("subject", 7)]),
      emit_event("item_removed", [("subject", 7)]),
    ])
    .expect("a step");
  play.step(3);
  assert_eq!(play.list_states("fetch"), ["done"]);

  // And once it is done.
  play.emit("death", "subject", 7);
  assert_eq!(play.list_states("fetch"), ["done"]);
  assert_eq!(play.count("fetch.entered"), 1);

  let mut refused: QuestPlay = QuestPlay::start(ENDED, &[]);

  refused.emit("death", "subject", 7);
  refused.set("fetch.asked", "true");
  refused.step(2);
  assert_eq!(refused.list_states("fetch"), ["cancelled"], "before it started");
}

#[test]
fn objectives_are_done_in_any_order_kept_by_a_save_and_opened_anew_with_their_state() {
  let mut play: QuestPlay = QuestPlay::start(PLACE, &[]);

  play.set("place.asked", "true");
  play.step(2);
  play.emit("item_added", "subject", 7);
  play.save_and_load();
  assert_eq!(play.list_states("place"), ["place"]);
  assert_eq!(play.list_done("place"), ["second"]);

  play.emit("death", "subject", 7);
  assert_eq!(play.list_states("place"), ["robbed"]);
  play.set("place.first", "true");
  play.step(2);
  assert_eq!(play.list_done("place"), Vec::<&str>::new(), "it is in another state");

  play.emit("item_removed", "subject", 7);
  assert_eq!(play.list_states("place"), ["place"]);
  assert_eq!(
    play.list_done("place"),
    ["first"],
    "what holds is done at once, and the event must happen again"
  );

  play.save_and_load();
  play.emit("item_added", "subject", 7);
  assert_eq!(play.list_states("place"), ["report"]);
  assert_eq!(play.count("place.entered"), 2, "an objective enters no state");
}

#[test]
fn an_objective_is_done_by_an_event_of_the_tick_that_entered_its_state() {
  let mut play: QuestPlay = QuestPlay::start(PLACE, &[]);

  play.set("place.asked", "true");
  play.step(2);
  play
    .stepper
    .step(["death", "item_removed", "item_added"].map(|event| emit_event(event, [("subject", 7)])))
    .expect("a step");
  play.step(3);
  assert_eq!(play.list_done("place"), ["second"]);

  // The last objective leads on in the tick in which it is done, so the event after it is heard in the next state.
  let mut last: QuestPlay = QuestPlay::start(PLACE, &[]);

  last.set("place.first", "true");
  last.set("place.asked", "true");
  last.step(3);
  assert_eq!(last.list_done("place"), ["first"]);
  last
    .stepper
    .step(["item_added", "item_removed"].map(|event| emit_event(event, [("subject", 7)])))
    .expect("a step");
  last.step(3);
  assert_eq!(last.list_states("place"), ["done"]);
}

#[test]
fn what_leaves_the_state_goes_before_an_objective_done_in_the_same_tick() {
  const LEFT: &str = "\
[fact.both]

[quest.left]
starts.at_once = { to = place }

[quest.left.states]
place.objectives.only = { done = { if = fact.both } }
place.next = done
place.transitions.lost = { if = fact.both, to = failed }
";
  let mut play: QuestPlay = QuestPlay::start(LEFT, &[]);

  play.step(3);
  play.set("both", "true");
  play.step(3);
  assert_eq!(play.list_states("left"), ["failed"]);
}

#[test]
fn an_objective_that_a_mod_adds_or_removes_opens_or_is_forgotten_in_a_save() {
  const ADDED: &str = place!(
    "\
place.objectives.first = { target = object.zat_first, done = { if = fact.place.first } }
place.objectives.second = { done = { on = item_added } }
place.objectives.third = { done = { if = fact.place.third } }
"
  );
  const ADDED_DONE: &str = place!(
    "\
place.objectives.first = { target = object.zat_first, done = { if = fact.place.first } }
place.objectives.second = { done = { on = item_added } }
place.objectives.third = { done = { if = not fact.place.third } }
"
  );
  const REMOVED: &str = place!(
    "\
place.objectives.first = { target = object.zat_first, done = { if = fact.place.first } }

[rule.place.third]
if = fact.place.third
do = set_fact(place.first)
"
  );
  let in_place = |fact: &str| -> QuestPlay {
    let mut play: QuestPlay = QuestPlay::start(PLACE, &[]);

    play.set(fact, "true");
    play.step(2);
    play.set("place.asked", "true");
    play.step(3);

    play
  };
  let mut added: QuestPlay = in_place("place.first");

  assert_eq!(added.load_into(ADDED), Vec::<String>::new());
  added.emit("item_added", "subject", 7);
  assert_eq!(added.list_states("place"), ["place"], "the added one is open");
  added.set("place.third", "true");
  added.step(2);
  assert_eq!(added.list_states("place"), ["report"]);

  let mut holds: QuestPlay = in_place("place.first");

  holds.load_into(ADDED_DONE);
  assert_eq!(
    holds.list_done("place"),
    ["first", "third"],
    "what the added one waits for holds"
  );

  let mut removed: QuestPlay = in_place("place.first");

  removed.load_into(REMOVED);
  assert_eq!(removed.list_states("place"), ["report"], "every objective left is done");

  let mut forgotten: QuestPlay = QuestPlay::start(PLACE, &[]);

  forgotten.set("place.asked", "true");
  forgotten.step(2);
  forgotten.emit("item_added", "subject", 7);
  forgotten.load_into(REMOVED);
  assert_eq!(forgotten.list_done("place"), Vec::<&str>::new());
}

#[test]
fn an_objective_counts_what_holds_on_entry_but_a_change_or_a_time_alone_must_come_in_the_state() {
  const WAITS: &str = "\
[fact.met]

[fact.asked]

[quest.waits]
starts.asked = { if = fact.asked, to = place }

[quest.waits.states]
place.objectives.changed = { done = { changed = met } }
place.objectives.changed_if = { done = { changed = met, if = fact.met } }
place.objectives.every_if = { done = { every = 1000, if = fact.met } }
place.objectives.timed = { done = { after = 0.2, if = fact.met } }
place.next = done
";
  let mut play: QuestPlay = QuestPlay::start(WAITS, &[]);

  play.set("met", "true");
  play.set("asked", "true");
  play.step(2);
  assert_eq!(play.list_done("waits"), ["changed_if", "every_if"]);

  play.save_and_load();
  play.step(60);
  assert_eq!(play.list_done("waits"), ["changed_if", "every_if", "timed"]);

  play.save_and_load();
  play.step(60);
  assert_eq!(play.list_states("waits"), ["place"]);
  play.set("met", "false");
  play.step(2);
  assert_eq!(play.list_states("waits"), ["done"]);
}

#[test]
fn one_event_completes_every_objective_it_may_and_leads_on() {
  const BOTH: &str = "\
[quest.both]
starts.at_once = { to = place }

[quest.both.states]
place.objectives.first = { done = { on = item_added } }
place.objectives.second = { done = { on = item_added } }
place.next = done
";
  let mut play: QuestPlay = QuestPlay::start(BOTH, &[]);

  play.step(3);
  play.emit("item_added", "subject", 7);
  assert_eq!(play.list_states("both"), ["done"]);
}

#[test]
fn objectives_follow_a_renamed_state_and_open_anew_when_it_is_entered_by_an_action() {
  const RENAMED: &str = "\
[fact.place.asked]

[fact.place.again]

[quest.place]
starts.asked = { if = fact.place.asked, to = site }
former.place = site

[quest.place.states]
site.objectives.first = { done = { on = death } }
site.objectives.second = { done = { on = item_added } }
site.next = done

[rule.place.again]
if = fact.place.again
do = enter_state(place, site)
";
  let mut play: QuestPlay = QuestPlay::start(PLACE, &[]);

  play.set("place.asked", "true");
  play.step(2);
  play.emit("item_added", "subject", 7);
  play.load_into(RENAMED);
  assert_eq!(play.list_states("place"), ["site"]);
  assert_eq!(play.list_done("place"), ["second"]);

  play.set("place.again", "true");
  play.step(3);
  assert_eq!(play.list_states("place"), ["site"]);
  assert_eq!(play.list_done("place"), Vec::<&str>::new());
}

/// Quest that pays by how it ends, whose actions take some of what was paid.
const PAID: &str = "\
[entity.bread]
item = bread

[item.bread]
type = consumable
weight = 0.3
cost = 1

[fact.end]

[fact.sold]

[fact.lost]

[fact.given]

[fact.shared]

[loadout.thanks]
money = 20
items.bread = { item = bread, count = 3 }

[quest.errand]
starts.at_once = { to = carry }
rewards = { money = 500, items.bread = { item = bread, count = 2 } }
transitions.lost = { if = fact.lost, to = failed }
transitions.sold = { if = fact.sold, to = done, rewards.money = 90, do = take_money(actor, 40) }
transitions.given = { if = fact.given, to = done, rewards.money = 0 }
transitions.shared = { if = fact.shared, to = done, rewards = { money = 5, loadout = thanks, items.bread.item = bread } }

[quest.errand.states]
carry.objectives.end.done = { if = fact.end }
carry.next = done
done.enter = take_money(actor, 1)
";

#[test]
fn a_quest_pays_once_as_it_ends_by_how_it_ends_and_before_its_actions() {
  for (fact, had) in [
    ("end", (499, vec!["bread", "bread"])),
    ("sold", (49, Vec::new())),
    ("given", (0, Vec::new())),
    ("lost", (0, Vec::new())),
    ("shared", (24, vec!["bread"; 4])),
  ] {
    let mut play: QuestPlay = QuestPlay::start(PAID, &[]);

    assert_eq!(play.list_had(), (0, Vec::new()));
    play.set(fact, "true");
    play.step(2);
    assert_eq!(play.list_had(), had, "{fact}");
    play.save_and_load();
    play.step(2);

    for other in ["end", "sold", "given", "lost", "shared"] {
      play.set(other, "true");
    }

    play.step(2);
    assert_eq!(play.list_had(), had, "{fact}, and nothing after it");
  }
}

#[test]
fn a_quest_that_an_action_ends_pays_what_it_pays_for_that_end() {
  for (state, had) in [("done", (499, 2)), ("cancelled", (0, 0))] {
    let mut play: QuestPlay = QuestPlay::start(PAID, &[]);
    let enter = || run_action("enter_state", None, &[("state_machine", "errand"), ("state", state)]);

    play.stepper.step([enter()]).expect("a step");
    play.step(2);

    let (money, items): (u32, Vec<&str>) = play.list_had();

    assert_eq!((money, items.len()), had, "{state}");
  }
}

/// Quest that the player is asked for by several people at once, each for what they want.
const BRING: &str = "\
[entity.chest]

[entity.bread]
item = bread

[item.bread]
type = consumable
weight = 0.3
cost = 1

[fact.started]
type = integer

[fact.ended]
type = integer

[fact.crowded]

[quest.bring]
parameters.giver = object
parameters.helper = ?object
parameters.item = definition(entity)
parameters.count = integer
parameters.price = integer
parameters.time = number
starts.welcome = { if = param.price > 1000, to = bring, do = give_money(actor, 1) }
starts.now = { if = quest_count(bring) < 2, to = bring, do = increment_fact(started) }
deadline = { after = param.time, to = failed }
rewards = { money = param.price, items.thanks = { item = param.item, count = param.count } }

[quest.bring.states]
bring.target = param.helper
bring.transitions.refused = { on = death, if = event.subject == param.helper, to = resting }
bring.transitions.brought = { if = item_count(actor, param.item) >= param.count, to = done }
resting.transitions.back = { after = 0.03, to = bring }
done.enter = increment_fact(ended)

[rule.asked]
on = item_removed
do = start_quest(bring, giver = event.subject, item = bread, count = 1, price = fact.started, time = 5)

[rule.crowded]
if = quest_count(bring) >= 2
do = set_fact(crowded)
";

/// [`BRING`] without its giver.
const NO_GIVER: &str = "\
[entity.chest]

[entity.bread]
item = bread

[item.bread]
type = consumable
weight = 0.3
cost = 1

[fact.started]
type = integer

[fact.ended]
type = integer

[fact.crowded]

[quest.bring]
parameters.helper = ?object
parameters.item = definition(entity)
parameters.count = integer
parameters.price = integer
parameters.time = number
starts.welcome = { if = param.price > 1000, to = bring, do = give_money(actor, 1) }
starts.now = { if = quest_count(bring) < 2, to = bring, do = increment_fact(started) }
deadline = { after = param.time, to = failed }
rewards = { money = param.price, items.thanks = { item = param.item, count = param.count } }

[quest.bring.states]
bring.target = param.helper
bring.transitions.refused = { on = death, if = event.subject == param.helper, to = resting }
bring.transitions.brought = { if = item_count(actor, param.item) >= param.count, to = done }
resting.transitions.back = { after = 0.03, to = bring }
done.enter = increment_fact(ended)

[rule.asked]
on = item_removed
do = start_quest(bring, item = bread, count = 1, price = fact.started, time = 5)

[rule.crowded]
if = quest_count(bring) >= 2
do = set_fact(crowded)
";

/// [`BRING`] with a parameter that became a text.
const OTHER_PRICE: &str = "\
[entity.chest]

[entity.bread]
item = bread

[item.bread]
type = consumable
weight = 0.3
cost = 1

[fact.started]
type = integer

[fact.ended]
type = integer

[fact.crowded]

[quest.bring]
parameters.giver = object
parameters.helper = ?object
parameters.item = definition(entity)
parameters.count = integer
parameters.price = text
parameters.time = number
starts.welcome = { if = param.count > 1000, to = bring, do = give_money(actor, 1) }
starts.now = { if = quest_count(bring) < 2, to = bring, do = increment_fact(started) }
deadline = { after = param.time, to = failed }
rewards = { money = 1, items.thanks = { item = param.item, count = param.count } }

[quest.bring.states]
bring.target = param.helper
bring.transitions.refused = { on = death, if = event.subject == param.helper, to = resting }
bring.transitions.brought = { if = item_count(actor, param.item) >= param.count, to = done }
resting.transitions.back = { after = 0.03, to = bring }
done.enter = increment_fact(ended)

[rule.asked]
on = item_removed
do = start_quest(bring, giver = event.subject, item = bread, count = 1, price = \"a lot\", time = 5)

[rule.crowded]
if = quest_count(bring) >= 2
do = set_fact(crowded)
";

impl QuestPlay {
  /// Starts `bring` with these `values` beside 2 loaves for 50 within a second, and returns what the game answers.
  fn ask(&mut self, values: &[(&str, &str)]) -> Vec<String> {
    let mut given: BTreeMap<&str, &str> = BTreeMap::from_iter([
      ("giver", "7"),
      ("item", "bread"),
      ("count", "2"),
      ("price", "50"),
      ("time", "1"),
    ]);

    given.extend(values.iter().copied());

    let given: Vec<(String, &str)> = given
      .into_iter()
      .filter(|(_, value)| !value.is_empty())
      .map(|(name, value)| (format!("values.{name}"), value))
      .collect();
    let parameters: Vec<(&str, &str)> = std::iter::once(("quest", "bring"))
      .chain(given.iter().map(|(name, value)| (name.as_str(), *value)))
      .collect();
    let mut refusals: Vec<String> = Vec::new();

    self
      .stepper
      .step_answered(
        [run_action("start_quest", None, &parameters)],
        LoopSpans::untimed(),
        |outcome| refusals.extend(outcome.err().map(|error| error.to_string())),
      )
      .expect("a step");

    refusals
  }

  /// Plays ticks for `seconds`.
  fn wait(&mut self, seconds: f64) {
    self.step((seconds / TICK.as_secs_f64()).round() as usize);
  }

  /// Takes the object `entity` out of the game.
  fn release(&mut self, entity: u64) {
    let tick: u64 = self.stepper.get_time().tick;

    self
      .stepper
      .restore(tick, |game| {
        let object = game.world.objects.find_by_raw(entity).expect("an object");

        assert!(game.release(object));

        Ok(())
      })
      .expect("the game");
  }
}

#[test]
fn a_quest_runs_as_many_times_as_it_is_started_each_with_its_own_values() {
  let mut play: QuestPlay = QuestPlay::start(BRING, &[]);

  assert_eq!(play.ask(&[]), Vec::<String>::new());
  assert_eq!(
    play.ask(&[("price", "70"), ("count", "5"), ("helper", "3")]),
    Vec::<String>::new()
  );
  assert_eq!(
    play.ask(&[]),
    ["quest 'bring' is not started: none of its 'starts' holds now"]
  );
  play.step(2);
  play.save_and_load();
  assert_eq!(play.list_states("bring"), ["bring", "bring"]);
  assert_eq!(play.count("started"), 2);

  let give = || run_action("give_item", Some(player_id()), &[("item", "bread")]);

  play.stepper.step([give(), give()]).expect("a step");
  play.step(2);
  assert_eq!(
    play.list_states("bring"),
    ["bring"],
    "the one that asks for 2 is over, and forgotten"
  );
  assert_eq!(
    play.list_had(),
    (50, vec!["bread"; 4]),
    "it pays what it was started with"
  );
  play.stepper.step([give()]).expect("a step");
  play.step(2);
  play.save_and_load();
  assert_eq!(play.list_states("bring"), Vec::<&str>::new());
  assert_eq!(play.list_had(), (120, vec!["bread"; 10]));
  assert_eq!(play.count("ended"), 2);

  assert_eq!(play.ask(&[("price", "2000"), ("count", "90")]), Vec::<String>::new());
  play.step(2);
  assert_eq!(play.count("started"), 2, "the first start that holds is taken");
  assert_eq!(play.list_had().0, 121);
}

#[test]
fn a_started_quest_is_refused_for_what_it_is_given() {
  let mut play: QuestPlay = QuestPlay::start(BRING, &[]);

  for (given, problem) in [
    (("giver", ""), "needs 'giver' (object)"),
    (("giver", "9999"), "cannot give 'giver'"),
    (("price", "a lot"), "cannot give 'price'"),
    (("price", "-5"), "rewards.money"),
    (("item", "brad"), "cannot give 'item': nothing declares [entity.brad]"),
    (("item", "chest"), "item"),
    (("helper", "9999"), "cannot give 'helper'"),
    (("prise", "5"), "takes no 'prise'; did you mean 'price'?"),
  ] {
    let refusals: Vec<String> = play.ask(&[given]);

    assert!(
      refusals.len() == 1 && refusals[0].contains(problem),
      "{given:?}: {refusals:?}"
    );
  }

  play.step(2);
  assert_eq!(play.list_states("bring"), Vec::<&str>::new());
}

#[test]
fn a_started_quest_ends_with_who_it_needs_and_goes_on_without_who_it_does_not() {
  let mut play: QuestPlay = QuestPlay::start(BRING, &[]);

  play.emit("item_removed", "subject", QuestPlay::BARMAN);
  play.ask(&[("helper", "3")]);
  play.step(2);
  play.release(QuestPlay::SULTAN);
  play.step(2);
  assert_eq!(play.list_states("bring"), ["bring", "bring"], "the helper is optional");

  play.save_and_load();
  play.release(QuestPlay::BARMAN);
  play.step(2);
  assert_eq!(play.list_states("bring"), Vec::<&str>::new());
  assert_eq!((play.count("ended"), play.list_had()), (0, (0, Vec::new())));
}

#[test]
fn a_deadline_counts_from_the_start_through_every_state_and_a_save() {
  let mut play: QuestPlay = QuestPlay::start(BRING, &[]);

  play.ask(&[("helper", "3"), ("time", "0.2")]);
  play.ask(&[("helper", "3"), ("time", "0.4")]);
  play.step(2);
  // Each time the state is left and entered anew.
  play.wait(0.05);
  play.emit("death", "subject", QuestPlay::SULTAN);
  play.wait(0.08);
  play.save_and_load();
  assert_eq!(play.list_states("bring"), ["bring", "bring"]);
  play.wait(0.08);
  assert_eq!(play.list_states("bring"), ["bring"], "the first ran out of time");
  play.wait(0.2);
  assert_eq!(play.list_states("bring"), Vec::<&str>::new());
  assert_eq!(play.count("ended"), 0);
}

#[test]
fn no_more_quests_start_than_may_run() {
  let mut play: QuestPlay = QuestPlay::start(BRING, &[]);

  for _ in 0..WorldStateMachines::MAX_STARTED {
    assert_eq!(
      play.ask(&[("price", "2000"), ("count", "9"), ("time", "1000")]),
      Vec::<String>::new()
    );
  }

  let refusals: Vec<String> = play.ask(&[("price", "2000"), ("count", "9"), ("time", "1000")]);

  assert!(
    refusals.len() == 1 && refusals[0].contains("1024 quests"),
    "{refusals:?}"
  );
}

#[test]
fn a_started_quest_goes_on_in_a_changed_definition_that_still_fits_it() {
  let mut play: QuestPlay = QuestPlay::start(BRING, &[]);

  play.ask(&[]);
  play.step(2);
  assert_eq!(play.load_into(NO_GIVER), Vec::<String>::new());
  play.release(QuestPlay::BARMAN);
  play.step(2);
  assert_eq!(play.list_states("bring"), ["bring"], "nothing in it is about the giver");

  play.load_into(OTHER_PRICE);
  assert_eq!(play.list_states("bring"), Vec::<&str>::new(), "its price is no text");
}

#[test]
fn a_started_quest_is_moved_by_its_number() {
  let mut play: QuestPlay = QuestPlay::start(BRING, &[]);

  play.ask(&[("count", "9")]);
  play.ask(&[("helper", "3")]);
  play.step(2);
  play
    .stepper
    .step([run_action(
      "enter_state",
      None,
      &[("state_machine", "bring"), ("state", "done"), ("number", "2")],
    )])
    .expect("a step");
  play.step(2);
  assert_eq!(play.list_states("bring"), ["bring"]);
  assert_eq!((play.count("ended"), play.list_had().0), (1, 50));
}

#[test]
fn what_ends_a_quest_in_the_tick_of_its_deadline_counts() {
  const ERRAND: &str = "\
[quest.errand]
starts.at_once = { to = walk }
deadline = { after = 0.2, to = failed }
states.walk.transitions.told = { on = death, to = done }
";
  let start = || QuestPlay::start(ERRAND, &[]);
  let mut play: QuestPlay = start();
  let mut due: usize = 0;

  while play.list_states("errand") == ["walk"] {
    play.step(1);
    due += 1;
  }

  assert_eq!(play.list_states("errand"), ["failed"]);

  // An event is heard in the tick of its command.
  for (before, state) in [(1, "done"), (0, "failed")] {
    let mut play: QuestPlay = start();

    play.step(due - before);
    play.emit("death", "subject", QuestPlay::SULTAN);
    assert_eq!(play.list_states("errand"), [state], "{before} ticks before");
  }
}

#[test]
fn a_deadline_added_to_an_older_save_counts_from_what_is_known() {
  const ERRAND: &str = "\
[quest.errand]
starts.at_once = { to = walk }
states.walk.transitions.told = { on = death, to = done }
";
  const HURRIED: &str = "\
[quest.errand]
starts.at_once = { to = walk }
deadline = { after = 0.2, to = failed }
states.walk.transitions.told = { on = death, to = done }
";
  let mut play: QuestPlay = QuestPlay::start(ERRAND, &[]);

  // A state entered late, in a game older than the time of the deadline.
  play.wait(0.5);
  play.set_state("errand", "waiting");
  play.load_older_into(HURRIED);
  assert_eq!(play.list_states("errand"), ["walk"]);
  play.wait(0.3);
  assert_eq!(play.list_states("errand"), ["failed"]);
}
