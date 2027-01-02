//! Rules of the world in a whole game: what wakes them, what they leave each other and what a save keeps.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_expression::{ConditionTermValue, ExpressionFieldValue};
use xrf_game_facts::{FactDefinitions, FactValue, FactValues};
use xrf_game_health::LastHit;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_script::{
  EmittedEvent, EventDefinitions, GameAction, GameObjectApi, LogicCause, LogicFiring, LogicSource, LogicStats,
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
         cost = 1\n[rule.robbery]\nif = fact.robbed\n\
         do = hit(actor, bullet, 0.2), give_item(actor, wpn_ak74)\n"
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
    "[rule.ambush]\non = item_added\ndo = attack(event.subject, actor)\n",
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
    LogicSource::StateMachine { .. } | LogicSource::Objective { .. } => panic!("a state machine in a game without one"),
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
type = definition(fact)

[rule.reward_first]
if = fact.due
do = set_fact(due, false), set_fact(reward, due)

[rule.reward_second]
if = fact.due
do = set_fact(due, false), set_fact(reward, reward)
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
if = fact.opened
do = set_fact(robbed, true)

[rule.b_opens]
if = fact.robbed
do = set_fact(opened)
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
every = 0.02
do = set_fact(locked)

[rule.first]
every = 0.02
once = true
do = set_fact(locked)

[rule.start]
if = fact.locked
do = set_fact(locked)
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
type = object

[rule.mourn]
on = death
if = not is_alive(event.subject)
do = resurrect(event.subject, 0.5), set_health(fact.victim, 0.5)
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
  assert_eq!(fired[0].fields.get_subject(), Some(victim));
  assert_eq!(&*fired[0].terms[0].text, "is_alive(event.subject)");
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
on = death
if = event.killer == actor
do = set_fact(murdered)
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
if = fact.opened
do = set_fact(robbed, false)

[rule.b_opens]
if = fact.robbed
once = true
do = set_fact(opened)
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
      "{RULES}\n[rule.added]\nif = fact.opened\ndo = set_fact(opened)\n"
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
changed = opened
if = fact.opened
do = increment_fact(paid)
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, with(state(), RULES));

  stepper.step([set("opened", "true")]).expect("a step");

  let game: &GameState = stepper.get_state();
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut corrected: GameState = with(
    state(),
    &RULES.replacen("if = fact.opened", "if = fact.opened\nonce = true", 1),
  );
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
if = fact.opened
do = emit_event(echo)

[rule.answer]
on = echo
if = fact.opened
do = emit_event(echo), emit_event(echo)
",
    ),
  );

  stepper.step([set("opened", "true")]).expect("a step");

  for _ in 0..15 {
    stepper.step([]).expect("a step");
  }

  assert_eq!(
    stepper.get_state().progress.emitted_events.len(),
    EmittedEvent::MAX_WAITING
  );

  stepper.step([set("opened", "false")]).expect("a step");
  assert!(stepper.get_state().progress.emitted_events.is_empty());
}

/// The handlers of the same attack are counted in `game_scripts`: two shots, two hits and a death.
#[test]
fn runs_for_each_shot_hit_and_death_that_handlers_hear_and_knows_who_caused_it() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = with(
      armed_state(),
      "\
[fact.told]

[rule.died]
on = death
if = event.subject == actor and event.killer != actor
do = set_health(event.killer, 0.5)

[rule.died_by_itself]
on = death
if = event.killer == event.subject
do = set_fact(told)

[rule.fired]
on = weapon_fired
do = set_fact(told)

[rule.hit]
on = hit
if = event.attacker != event.subject and is_alive(event.attacker)
do = set_fact(told)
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

      (rule.name.as_str(), firing.fields.get_subject())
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
type = object

[fact.doomed]

[fact.healed]

[fact.hunted]

[rule.a_kills]
if = fact.doomed
do = set_health(fact.boss, 0)

[rule.b_heals]
if = fact.healed
do = resurrect(fact.boss)

[rule.c_is_dead]
if = fact.hunted and not is_alive(fact.boss)
do = set_health(actor, 1)

[rule.d_is_back]
if = fact.healed and is_alive(fact.boss)
do = set_health(actor, 1)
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
if = fact.brought >= 3 and not (fact.told and fact.due)
do = set_health(actor, 1)

[rule.b_pays]
if = fact.due
do = set_fact(due, false)

[rule.c_tells]
if = fact.brought >= 3
do = set_fact(told)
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
changed = brought
if = not fact.closed and health(actor) > 0.5
do = set_health(actor, 1)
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
if = fact.robbed_{number}
do = set_fact(robbed_{number})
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
type = object

[event.jup.signal]
fields = { subject = ?object, scanner = object }

[rule.send]
if = fact.opened
do = emit_event(jup.signal, scanner = actor, subject = fact.finder)

[rule.receive]
on = jup.signal
if = event.scanner == actor and event.subject == none
do = set_fact(opened, false)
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

  let mut loaded: LoopStepper<GameState> = LoopStepper::at(TICK, 1, loaded);

  for stepper in [&mut stepper, &mut loaded] {
    stepper.step([]).expect("a step");
    assert_eq!(get(stepper.get_state(), "opened"), FactValue::Boolean(false));
    assert!(stepper.get_state().progress.emitted_events.is_empty());
  }

  let mut without: GameState = with(state(), "[fact.opened]\n[fact.finder]\ntype = object\n");
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = without.read_saved(&body).expect("read");

  assert!(
    notes.iter().any(|note| format!("{note:?}").contains("jup.signal")),
    "{notes:?}"
  );
  assert!(saved.progress.emitted_events.is_empty());
}

#[test]
fn an_action_keeps_and_passes_on_what_it_reads_of_facts_and_events() {
  const RULES: &str = "\
[entity.medkit]

[entity.actor]

[fact.opened]

[fact.player]
type = definition(entity)

[fact.price]
type = integer
default = 3

[fact.paid]
type = integer

[fact.wanted]
type = definition(entity)
default = medkit

[fact.found]
type = definition(entity)

[fact.nothing]
type = definition(entity)

[fact.buyer]
type = object

[fact.total]
type = integer

[fact.delay]
type = integer

[fact.heard]

[event.offer]
fields = { price = number, place = text, buyer = ?object }

[event.echo]
fields = { price = number, place = text }

[rule.send]
if = fact.opened
do = set_fact(player, actor), set_fact(paid, fact.price), set_fact(found, fact.wanted), set_fact(found, fact.nothing), emit_event(offer, \
price = fact.price, place = \"the gate\", buyer = actor), add_fact(total, fact.price), set_health(actor, fact.price)

[rule.pass]
on = offer
if = event.price == fact.paid and event.buyer != none
do = set_fact(buyer, event.buyer), emit_event(echo, price = event.price, place = event.place, delay = fact.delay), \
give_money(event.buyer, fact.total)

[rule.hear]
on = echo
if = event.price == 3 and fact.player == actor
do = set_fact(heard)
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, with(state(), RULES));

  stepper.step([set("opened", "true")]).expect("a step");
  stepper.step([]).expect("a step");

  let game: &GameState = stepper.get_state();
  let text: Option<&ExpressionFieldValue> = game.progress.emitted_events[0].fields.get("place");

  assert_eq!(text, Some(&ExpressionFieldValue::Text("the gate".into())));

  stepper.step([]).expect("a step");

  let game: &GameState = stepper.get_state();

  assert_eq!(get(game, "paid"), FactValue::Integer(3));
  assert_eq!(get(game, "buyer"), FactValue::Object(Some(player_id())));
  assert_eq!(get(game, "heard"), FactValue::Boolean(true));
  assert_eq!(get(game, "total"), FactValue::Integer(3));
  assert_eq!(game.get_inventory().stores.money.get(player_id()), 3);
  assert_eq!(
    game
      .logic_trace
      .iter()
      .flat_map(|firing| &firing.actions)
      .filter_map(|action| action.error.as_ref())
      .map(ToString::to_string)
      .collect::<Vec<String>>(),
    [
      "the value it reads is none",
      "parameter 'health': is 3, and takes a number from 0 to 1"
    ]
  );
  assert_eq!(
    get(game, "found"),
    FactValue::Definition(Some(String::from("medkit"))),
    "a value that is none sets nothing"
  );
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
fields = { subject = object }

[rule.tell]
if = fact.opened
do = emit_event(told, subject = actor), emit_event(told, subject = actor)

[rule.hear]
on = told
if = chance(0.5) or fact.opened
do = set_fact(opened)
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
