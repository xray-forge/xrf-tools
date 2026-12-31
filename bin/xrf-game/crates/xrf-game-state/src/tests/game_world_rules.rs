//! Rules of the world in a whole game: what wakes them, what they leave each other and what a save keeps.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_expression::ConditionTermValue;
use xrf_game_facts::{FactDefinitions, FactValue, FactValues};
use xrf_game_health::LastHit;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_script::{
  EventDefinitions, GameAction, GameObjectApi, LogicCause, LogicEvent, LogicFiring, LogicSource, LogicStats,
  RuleDefinitions, RuleId, SetHealthAction,
};
use xrf_game_serialization::StateReadNote;

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_state, attack};
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::fixture_states::{emit_event, order_attack, player_id, set_fact, state, static_data_mut};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

const TICK: Duration = Duration::from_millis(10);

/// Gives `game` the facts and rules of `definitions`.
fn with(mut game: GameState, definitions: &str) -> GameState {
  let GameDefinitions {
    facts, events, rules, ..
  } = read_definitions(definitions);
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.events = events;
  data.world_rules = rules;

  game
}

#[test]
fn a_rule_hits_a_creature_and_gives_it_an_item() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = with(
      armed_state(),
      &format!(
        "{DAMAGE_TYPES}[fact.robbed]\n[entity.wpn_ak74]\nitem = rifle\n[item.rifle]\ntype = miscellaneous\nweight = 1\n\
         cost = 1\n[rule.robbery]\nif = robbed\n\
         do.1 = {{ action = hit, entity = actor, damage_type = bullet, power = 0.2 }}\n\
         do.2 = {{ action = give_item, entity = actor, item = wpn_ak74 }}\n"
      ),
    );

    game.world.objects.bring_online(player_id(), 0);

    game
  });
  let count = |stepper: &SyncTestStepper| stepper.get_state().world.objects.get_children(player_id()).len();

  stepper.run([], 1);

  let held: usize = count(&stepper);

  stepper.run([set("robbed", "true")], 3);

  let objects = &stepper.get_state().world.objects;

  assert_eq!(count(&stepper), held + 1);
  assert!(
    objects
      .get_creatures()
      .get(player_id())
      .is_some_and(|creature| creature.health < 1.0)
  );
}

/// Returns the shooter's game, with a rule by which it attacks the player when told of an item, and its id.
fn ambush() -> (GameState, ObjectId) {
  let mut game: GameState = armed_state();
  let shooter: ObjectId = add_shooter(&mut game);

  arm(&mut game, (shooter, 30));

  let game: GameState = with(
    game,
    "[rule.ambush]\nwhen.event = item_added\ndo.1 = { action = attack, entity = subject, target = actor }\n",
  );

  (game, shooter)
}

fn tell(subject: ObjectId) -> GameCommand {
  emit_event("item_added", [("subject", subject.get_raw())])
}

fn is_shot(events: &[GameEvent]) -> bool {
  events.iter().any(|event| matches!(event, GameEvent::Shot(_)))
}

/// Returns the ticks from `command` to the first shot after it.
fn count_ticks_to_shot(create: fn(ObjectId) -> GameCommand) -> Option<usize> {
  let (mut stepper, shooter): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(ambush);
  let mut command: Option<GameCommand> = Some(create(shooter));

  (0..200).find(|_| is_shot(&stepper.step(command.take())))
}

#[test]
fn an_attack_a_rule_orders_begins_in_the_next_tick() {
  let ordered: usize = count_ticks_to_shot(|shooter| order_attack(shooter, player_id())).expect("a shot");

  assert_eq!(count_ticks_to_shot(tell), Some(ordered + 1));
}

#[test]
fn an_attack_ordered_again_all_the_time_still_shoots() {
  let (mut stepper, shooter): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(ambush);

  assert!((0..20).any(|_| is_shot(&stepper.run([tell(shooter)], 10))));
}

fn set(fact: &str, value: &str) -> GameCommand {
  set_fact(fact, Some(value))
}

fn get(game: &GameState, name: &str) -> FactValue {
  let definitions: &FactDefinitions = &game.static_data.facts;

  definitions
    .find(name)
    .and_then(|fact| FactValues::new(definitions, &game.progress.facts).get(fact))
    .cloned()
    .expect("a declared fact")
}

/// Returns the rule of `firing`; these games have no state machine.
fn get_rule(firing: &LogicFiring) -> RuleId {
  match firing.source {
    LogicSource::Rule(rule) => rule,
    LogicSource::StateMachine { .. } => panic!("a state machine in a game without one"),
  }
}

/// Returns the rules that fired, oldest first, each with its tick.
fn list_fired(game: &GameState) -> Vec<String> {
  let rules: &RuleDefinitions = &game.static_data.world_rules;
  let mut fired: Vec<String> = game
    .logic_trace
    .iter()
    .map(|firing| format!("{} {}", firing.tick, rules.get(get_rule(firing)).expect("a rule").name))
    .collect();

  fired.reverse();

  fired
}

#[test]
fn gives_one_reward_when_two_rules_wait_for_one_fact() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    with(
      state(),
      "\
[fact.due]

[fact.reward]
type = definition
kind = fact

[rule.reward_first]
if = due
do.1 = { action = set_fact, fact = due, value = false }
do.2 = { action = set_fact, fact = reward, value = due }

[rule.reward_second]
if = due
do.1 = { action = set_fact, fact = due, value = false }
do.2 = { action = set_fact, fact = reward, value = reward }
",
    ),
  );

  stepper.step([]).expect("a step");
  stepper.step([set("due", "true")]).expect("a step");
  stepper.step([]).expect("a step");

  let game: &GameState = stepper.get_state();

  assert_eq!(list_fired(game), ["1 reward_first"]);
  assert_eq!(get(game, "due"), FactValue::Boolean(false));
  assert_eq!(get(game, "reward"), FactValue::Definition(Some(String::from("due"))));
}

#[test]
fn wakes_rules_on_the_next_tick_by_the_facts_rules_set_and_not_by_a_value_kept() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    with(
      state(),
      "\
[fact.opened]

[fact.robbed]

[rule.a_told]
if = opened
do.1 = { action = set_fact, fact = robbed, value = true }

[rule.b_opens]
if = robbed
do.1 = { action = set_fact, fact = opened }
",
    ),
  );

  stepper.step([set("robbed", "true")]).expect("a step");
  stepper.step([]).expect("a step");
  stepper.step([]).expect("a step");
  stepper.step([set("robbed", "true")]).expect("a step");

  assert_eq!(list_fired(stepper.get_state()), ["0 b_opens", "1 a_told"]);
}

#[test]
fn evaluates_a_new_rule_once_and_runs_by_time_and_once_in_a_game() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    with(
      state(),
      "\
[fact.locked]
default = true

[rule.every_other]
when.every = 0.02
do.1 = { action = set_fact, fact = locked }

[rule.first]
when = { every = 0.02 }
once = true
do.1 = { action = set_fact, fact = locked }

[rule.start]
if = locked
do.1 = { action = set_fact, fact = locked }
",
    ),
  );

  for _ in 0..5 {
    stepper.step([]).expect("a step");
  }

  assert_eq!(
    list_fired(stepper.get_state()),
    ["0 start", "2 every_other", "2 first", "4 every_other"]
  );
}

#[test]
fn runs_for_each_death_with_the_dead_creature_as_its_subject() {
  let mut game: GameState = with(
    armed_state(),
    "\
[fact.victim]
type = entity

[rule.mourn]
when.event = death
if = not is_alive(subject)
do.1 = { action = set_health, entity = subject, health = 0.5 }
do.2 = { action = set_health, entity = victim, health = 0.5 }
",
  );
  let victim: ObjectId = add_shooter(&mut game);
  let mut api: GameObjectApi<'_> = game.open_scripts(0);

  assert_eq!(SetHealthAction { health: 0.0 }.run(&mut api, victim), Ok(()));
  api.close();

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper.step([]).expect("a step");
  stepper.step([]).expect("a step");

  let fired: Vec<&LogicFiring> = stepper.get_state().logic_trace.iter().collect();

  assert_eq!(fired.len(), 1);
  assert_eq!(
    Some(fired[0].cause.clone()),
    EventDefinitions::default().find("death").map(LogicCause::Event)
  );
  assert_eq!(fired[0].roles.get_subject(), Some(victim));
  assert_eq!(&*fired[0].terms[0].text, "is_alive(subject)");
  assert_eq!(
    fired[0]
      .actions
      .iter()
      .map(|action| action.error.is_none())
      .collect::<Vec<bool>>(),
    [true, false],
    "no fact names a victim"
  );
}

#[test]
fn names_the_killer_of_a_creature_that_dies_of_an_earlier_hit_across_a_save() {
  const RULES: &str = "\
[fact.murdered]

[rule.murder]
when.event = death
if = killer == actor
do.1 = { action = set_fact, fact = murdered }
";

  let mut game: GameState = with(armed_state(), RULES);
  let victim: ObjectId = add_shooter(&mut game);
  let last: LastHit = LastHit {
    owner: player_id(),
    weapon: None,
  };

  game.world.stores.health.last_hits.insert(victim, last, 0);

  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut game: GameState = with(armed_state(), RULES);
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = game.read_saved(&body).expect("read");

  assert!(notes.is_empty(), "{notes:?}");
  game.load_saved(saved).expect("loaded");

  let mut api: GameObjectApi<'_> = game.open_scripts(0);

  assert_eq!(SetHealthAction { health: 0.0 }.run(&mut api, victim), Ok(()));
  api.close();

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper.step([]).expect("a step");
  stepper.step([]).expect("a step");

  assert_eq!(get(stepper.get_state(), "murdered"), FactValue::Boolean(true));
}

/// The load comes between a fact's change by a rule and the tick it wakes the next, and the tree has a new rule.
#[test]
fn a_load_goes_on_as_the_game_did_and_evaluates_only_a_rule_new_to_the_save() {
  const RULES: &str = "\
[fact.opened]

[fact.robbed]

[rule.a_told]
if = opened
do.1 = { action = set_fact, fact = robbed, value = false }

[rule.b_opens]
if = robbed
once = true
do.1 = { action = set_fact, fact = opened }
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, with(state(), RULES));

  stepper.step([set("robbed", "true")]).expect("a step");

  let game: &GameState = stepper.get_state();
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let load = |definitions: &str| -> GameState {
    let mut loaded: GameState = with(state(), definitions);
    let (saved, notes): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(&body).expect("read");

    assert!(notes.is_empty(), "{notes:?}");
    loaded.load_saved(saved).expect("loaded");

    loaded
  };
  let loaded: GameState = load(RULES);

  assert_eq!(GameStateDigest::of(1, &loaded), GameStateDigest::of(1, game));

  let mut added: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    load(&format!(
      "{RULES}\n[rule.added]\nif = opened\ndo.1 = {{ action = set_fact, fact = opened }}\n"
    )),
  );

  added.step([]).expect("a step");
  added.step([]).expect("a step");

  assert_eq!(list_fired(added.get_state()), ["0 a_told", "0 added"]);
  assert_eq!(Arc::strong_count(&added.get_state().static_data.world_rules), 1);
}

#[test]
fn a_rule_that_ran_before_it_was_made_to_run_once_runs_no_second_time() {
  const RULES: &str = "\
[fact.opened]

[fact.paid]
type = integer

[rule.pays]
when.changed = opened
if = opened
do.1 = { action = add_fact, fact = paid }
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, with(state(), RULES));

  stepper.step([set("opened", "true")]).expect("a step");

  let game: &GameState = stepper.get_state();
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut corrected: GameState = with(state(), &RULES.replacen("if = opened", "if = opened\nonce = true", 1));
  let (saved, _): (GameSaved, Vec<StateReadNote>) = corrected.read_saved(&body).expect("read");

  corrected.load_saved(saved).expect("loaded");

  let mut corrected: LoopStepper<GameState> = LoopStepper::new(TICK, corrected);

  for stepper in [&mut stepper, &mut corrected] {
    stepper.step([set("opened", "false")]).expect("a step");
    stepper.step([set("opened", "true")]).expect("a step");
  }

  assert_eq!(get(stepper.get_state(), "paid"), FactValue::Integer(2));
  assert_eq!(get(corrected.get_state(), "paid"), FactValue::Integer(1));
}

/// Each event comes back as two while `opened` holds, which a check at load cannot tell from a rule that ends.
#[test]
fn events_that_multiply_stop_at_a_limit_and_the_game_goes_on() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    with(
      state(),
      "\
[fact.opened]

[event.echo]

[rule.shout]
if = opened
do.1 = { action = emit_event, event = echo }

[rule.answer]
when.event = echo
if = opened
do.1 = { action = emit_event, event = echo }
do.2 = { action = emit_event, event = echo }
",
    ),
  );

  stepper.step([set("opened", "true")]).expect("a step");

  for _ in 0..15 {
    stepper.step([]).expect("a step");
  }

  assert_eq!(
    stepper.get_state().progress.emitted_events.len(),
    LogicEvent::MAX_EMITTED
  );

  stepper.step([set("opened", "false")]).expect("a step");
  assert!(stepper.get_state().progress.emitted_events.is_empty());
}

/// The callbacks of the same attack are counted in `game_scripts`: two shots, two hits and a death.
#[test]
fn runs_for_each_shot_hit_and_death_that_callbacks_hear_and_knows_who_caused_it() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = with(
      armed_state(),
      "\
[fact.told]

[rule.died]
when.event = death
if = subject == actor and killer != actor
do.1 = { action = set_health, entity = killer, health = 0.5 }

[rule.died_by_itself]
when.event = death
if = killer == subject
do.1 = { action = set_fact, fact = told }

[rule.fired]
when.event = weapon_fired
do.1 = { action = set_fact, fact = told }

[rule.hit]
when.event = hit
if = attacker != subject and is_alive(attacker)
do.1 = { action = set_fact, fact = told }
",
    );
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (stalker, 30));

    (game, stalker)
  });

  attack(&mut stepper, stalker);

  let game: &GameState = stepper.get_state();
  let mut fired: Vec<(&str, Option<ObjectId>)> = game
    .logic_trace
    .iter()
    .map(|firing| {
      let rule = game.static_data.world_rules.get(get_rule(firing)).expect("a rule");

      (rule.name.as_str(), firing.roles.get_subject())
    })
    .collect();

  fired.sort_unstable();
  assert_eq!(
    fired,
    [
      ("died", Some(player_id())),
      ("fired", Some(stalker)),
      ("fired", Some(stalker)),
      ("hit", Some(player_id())),
      ("hit", Some(player_id())),
    ]
  );
  assert_eq!(
    game
      .world
      .objects
      .get_creatures()
      .get(stalker)
      .map(|creature| creature.health),
    Some(0.5),
    "the killer's"
  );
}

#[test]
fn runs_when_a_creature_dies_or_lives_again_long_after_the_facts_were_set() {
  let mut game: GameState = with(
    armed_state(),
    "\
[fact.boss]
type = entity

[fact.doomed]

[fact.healed]

[fact.hunted]

[rule.a_kills]
if = doomed
do.1 = { action = set_health, entity = boss, health = 0 }

[rule.b_heals]
if = healed
do.1 = { action = set_health, entity = boss, health = 1 }

[rule.c_is_dead]
if = hunted and not is_alive(boss)
do.1 = { action = set_health, entity = actor, health = 1 }

[rule.d_is_back]
if = healed and is_alive(boss)
do.1 = { action = set_health, entity = actor, health = 1 }
",
  );
  let boss: ObjectId = add_shooter(&mut game);
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper
    .step([set("boss", &boss.to_string()), set("hunted", "true")])
    .expect("a step");
  stepper.step([]).expect("a step");
  stepper.step([set("doomed", "true")]).expect("a step");
  stepper.step([]).expect("a step");
  stepper.step([set("healed", "true")]).expect("a step");
  stepper.step([]).expect("a step");

  assert_eq!(
    list_fired(stepper.get_state()),
    ["2 a_kills", "3 c_is_dead", "4 b_heals", "4 d_is_back"]
  );
}

#[test]
fn runs_each_time_its_condition_becomes_true_and_not_while_it_stays_so() {
  const RULES: &str = "\
[fact.brought]
type = integer

[fact.due]

[fact.told]

[rule.a_enough]
if = brought >= 3 and not (told and due)
do.1 = { action = set_health, entity = actor, health = 1 }

[rule.b_pays]
if = due
do.1 = { action = set_fact, fact = due, value = false }

[rule.c_tells]
if = brought >= 3
do.1 = { action = set_fact, fact = told }
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, with(armed_state(), RULES));

  // At tick 1, `a_enough` hears of `told`, which does not make it true anew.
  for brought in ["3", "4", "2", "5"] {
    stepper.step([set("brought", brought)]).expect("a step");
  }

  // A rule that ends its own condition is ready for the next tick.
  stepper.step([set("due", "true")]).expect("a step");
  stepper.step([set("due", "true")]).expect("a step");

  let game: &GameState = stepper.get_state();

  assert_eq!(
    list_fired(game),
    [
      "0 a_enough",
      "0 c_tells",
      "3 a_enough",
      "3 c_tells",
      "4 b_pays",
      "5 b_pays"
    ]
  );

  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut loaded: GameState = with(armed_state(), RULES);
  let (saved, _): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(&body).expect("read");

  loaded.load_saved(saved).expect("loaded");

  let mut loaded: LoopStepper<GameState> = LoopStepper::at(TICK, 6, loaded);

  loaded.step([set("brought", "6")]).expect("a step");
  assert!(
    !list_fired(loaded.get_state()).contains(&String::from("6 c_tells")),
    "it held in the save"
  );
}

#[test]
fn runs_at_each_change_of_the_facts_it_names_and_reads_the_rest_as_guards() {
  let game: GameState = with(
    armed_state(),
    "\
[fact.brought]
type = integer

[fact.closed]

[rule.counts]
when.changed = brought
if = not closed and health(actor) > 0.5
do.1 = { action = set_health, entity = actor, health = 1 }
",
  );
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper.step([]).expect("a step");
  stepper.step([set("brought", "1")]).expect("a step");
  stepper.step([set("brought", "2")]).expect("a step");
  stepper.step([set("closed", "true")]).expect("a step");
  stepper.step([set("brought", "3")]).expect("a step");
  stepper.step([set("closed", "false")]).expect("a step");

  assert_eq!(list_fired(stepper.get_state()), ["1 counts", "2 counts"]);
}

#[test]
fn evaluates_only_the_rules_that_a_change_wakes_however_many_wait() {
  let declare = |number: u32| {
    format!(
      "\
[fact.robbed_{number}]

[rule.told_{number}]
if = robbed_{number}
do.1 = {{ action = set_fact, fact = robbed_{number} }}
"
    )
  };
  let mut stepper: LoopStepper<GameState> =
    LoopStepper::new(TICK, with(state(), &(0..100).map(declare).collect::<String>()));

  // Each rule is evaluated once as the game first has it.
  stepper.step([]).expect("a step");
  stepper.step([set("robbed_7", "true")]).expect("a step");

  for _ in 0..10 {
    stepper.step([]).expect("a step");
  }

  assert_eq!(
    stepper.get_state().logic_trace.get_stats(),
    LogicStats {
      triggered: 101,
      evaluated: 101,
      fired: 1,
    }
  );
}

/// The save is taken between the tick that emits the event and the one that hears it.
#[test]
fn an_action_emits_a_declared_event_that_the_next_tick_hears_also_after_a_load() {
  const RULES: &str = "\
[fact.opened]

[fact.finder]
type = entity

[event.jup.signal]
roles = subject, scanner

[rule.send]
if = opened
do.1 = { action = emit_event, event = jup.signal, roles.scanner = actor, roles.subject = finder }

[rule.receive]
when.event = jup.signal
if = scanner == actor and subject == none
do.1 = { action = set_fact, fact = opened, value = false }
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, with(state(), RULES));

  stepper.step([set("opened", "true")]).expect("a step");

  let game: &GameState = stepper.get_state();
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");

  assert_eq!(list_fired(game), ["0 send"]);

  let mut loaded: GameState = with(state(), RULES);
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(&body).expect("read");

  assert!(notes.is_empty(), "{notes:?}");
  loaded.load_saved(saved).expect("loaded");
  assert_eq!(GameStateDigest::of(1, &loaded), GameStateDigest::of(1, game));

  let mut loaded: LoopStepper<GameState> = LoopStepper::new(TICK, loaded);

  for stepper in [&mut stepper, &mut loaded] {
    stepper.step([]).expect("a step");
    assert_eq!(get(stepper.get_state(), "opened"), FactValue::Boolean(false));
    assert!(stepper.get_state().progress.emitted_events.is_empty());
  }

  let mut without: GameState = with(state(), "[fact.opened]\n[fact.finder]\ntype = entity\n");
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = without.read_saved(&body).expect("read");

  assert!(
    notes.iter().any(|note| format!("{note:?}").contains("jup.signal")),
    "{notes:?}"
  );
  assert!(saved.progress.emitted_events.is_empty());
}

#[test]
fn two_events_of_one_subject_in_a_tick_draw_apart() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    with(
      state(),
      "\
[fact.opened]

[event.told]
roles = subject

[rule.tell]
if = opened
do.1 = { action = emit_event, event = told, roles.subject = actor }
do.2 = { action = emit_event, event = told, roles.subject = actor }

[rule.hear]
when.event = told
if = chance(0.5) or opened
do.1 = { action = set_fact, fact = opened }
",
    ),
  );

  stepper.step([set("opened", "true")]).expect("a step");
  stepper.step([]).expect("a step");

  let game: &GameState = stepper.get_state();
  let draws: Vec<&ConditionTermValue> = game
    .logic_trace
    .iter()
    .take(2)
    .map(|firing| &firing.terms[0].value)
    .collect();

  assert_eq!(list_fired(game), ["0 tell", "1 hear", "1 hear"]);
  assert!(matches!(draws[0], ConditionTermValue::Draw(_)), "{draws:?}");
  assert_ne!(draws[0], draws[1]);
}
