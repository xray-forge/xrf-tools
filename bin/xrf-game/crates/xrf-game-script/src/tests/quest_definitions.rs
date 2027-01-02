//! Quests read from definitions: the states they have unwritten, and what is refused and warned of.

use xrf_game_serialization::StateKeyChanges;

use crate::logic::quest::quest_target::QuestTarget;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;
use crate::logic::wake::logic_moment::LogicMoment;
use crate::tests::state_machine_definitions::{read, read_patched};

const FETCH: &str = "\
[quest.fetch]
starts.asked = { if = fact.met, to = search }
transitions.refused = { on = death, if = event.subject == actor, to = failed }

[quest.fetch.states]
search.transitions.found = { if = fact.opened, to = done }
";

/// Returns the issues of the quest `fetch` with `fields` beside one that starts and ends.
fn read_issues(fields: &str) -> Vec<String> {
  read(&format!("{FETCH}{fields}\n")).1
}

#[test]
fn a_quest_waits_first_and_has_its_endings_without_writing_them() {
  let (state_machines, issues) = read(FETCH);

  assert_eq!(issues, Vec::<String>::new());

  let quest: &DeclaredStateMachine = state_machines.iter().next().expect("the quest").1;
  let list = |state: &str| -> Vec<String> {
    quest
      .list_transitions(quest.find_state(state).expect("a state"))
      .map(|transition| transition.get_path(quest.form))
      .collect()
  };

  assert_eq!(quest.initial, "waiting");
  assert_eq!(list("waiting"), ["starts.asked"], "no shared transition leaves it");
  assert_eq!(
    list("search"),
    ["states.search.transitions.found", "transitions.refused"]
  );

  for ending in ["done", "failed", "cancelled"] {
    assert!(quest.find_state(ending).is_some_and(|state| state.is_final), "{ending}");
  }
}

#[test]
fn a_quest_is_asked_about_as_a_state_machine_and_by_how_it_ended() {
  let issues: Vec<String> = read_issues(
    "\
[rule.paid]
if = has_ended(fetch, done) or has_ended(fetch) or in_state(fetch, waiting)
do = set_fact(opened), enter_state(fetch, cancelled)
",
  );

  assert_eq!(issues, Vec::<String>::new());

  let issues: Vec<String> = read_issues("[rule.paid]\nif = in_state(fetch, serch)\ndo = set_fact(opened)\n");

  assert!(issues[0].contains("did you mean 'search'?"), "{issues:?}");

  let issues: Vec<String> = read_issues("[rule.paid]\nif = has_ended(fetch, dne)\ndo = set_fact(opened)\n");

  assert!(issues[0].contains("did you mean 'done'?"), "{issues:?}");
}

#[test]
fn refuses_what_would_start_a_quest_from_outside_or_move_it_past_its_end() {
  for (fields, problem) in [
    (
      "waiting.enter = set_fact(met)",
      "states.waiting: is a state that every quest has before it starts",
    ),
    (
      "done.transitions.again = { if = fact.met, to = search }",
      "states.done.transitions: leaves a final state, which nothing does",
    ),
    (
      "search.transitions.lost = { if = fact.met, to = serch }",
      "states.search.transitions.lost.to: the quest has no state 'serch'; did you mean 'search'?",
    ),
    (
      "\n[state_machine.fetch]\ninitial = a\nstates.a.final = true",
      "shares its name with a state machine",
    ),
    (
      "\n[rule.move]\nif = fact.met\ndo = enter_state(fetch, waiting)",
      "starts the quest 'fetch', which only its own 'starts' do",
    ),
    (
      "\n[rule.move]\nif = fact.met\ndo = start_state_machine(fetch)",
      "starts the quest 'fetch', which only its own 'starts' do",
    ),
    (
      "search.transitions.back = { if = fact.met, to = waiting }",
      "states.search.transitions.back.to: leads back to 'waiting', and a quest starts once",
    ),
    (
      "\n[quest.fetch.former]\nlook = waiting",
      "former.look: leads back to 'waiting', and a quest starts once",
    ),
    (
      "\n[quest.fetch.former]\nsearch = done",
      "former.search: the quest still has the state 'search'",
    ),
    (
      "\n[quest.fetch.former]\nlook = serch",
      "former.look: the quest has no state 'serch'; did you mean 'search'?",
    ),
  ] {
    let issues: Vec<String> = read_issues(fields);

    assert!(
      issues.iter().any(|issue| issue.contains(problem)),
      "{fields}: {issues:?}"
    );
  }
}

#[test]
fn warns_of_a_quest_that_never_starts_or_never_ends_or_stays_in_a_state() {
  for (quest, problem) in [
    (
      "[quest.a]\nstates.b.transitions.c = { if = fact.met, to = done }",
      "never starts: write what starts it under 'starts'",
    ),
    (
      "[quest.a]\nstarts.met = { if = fact.met, to = b }\nstates.b.enter = set_fact(opened)",
      "never ends: no transition leads to 'done', 'failed' or 'cancelled'",
    ),
    (
      "[quest.a]\nstarts.met = { if = fact.met, to = b }\nstarts.opened = { if = fact.opened, to = done }\n\
       states.b.enter = set_fact(opened)",
      "never leaves its state 'b': lead it to 'done', 'failed' or 'cancelled'",
    ),
    (
      "[quest.a]\nstarts.met = { if = fact.met, to = done }\nstates.failed.enter = set_fact(opened)",
      "has a state 'failed' that nothing leads to",
    ),
    (
      "[quest.a]\nrewards.money = 5\nstarts.met = { if = fact.met, to = done, rewards.money = 9 }",
      "never pays its 'rewards', as each transition to 'done' has its own",
    ),
  ] {
    let (_, issues) = read(quest);

    assert_eq!(issues.len(), 1, "{quest}: {issues:?}");
    assert!(issues[0].contains(problem), "{quest}: {issues:?}");
  }
}

#[test]
fn a_state_asked_for_before_a_save_is_entered_by_its_new_name_or_not_at_all() {
  let (definitions, _) = read(FETCH);
  let id: StateMachineInstanceId = definitions.find_instance("fetch", None).expect("the quest");
  let mut asked: WorldStateMachines = WorldStateMachines::default();

  asked.enter(id, "search", LogicMoment::default());
  asked.request(&definitions, id, Some("search")).expect("a state it has");

  let load = |text: &str| -> (Vec<String>, String, Vec<String>) {
    let (definitions, issues): (StateMachineDefinitions, Vec<String>) = read(text);
    let mut loaded: WorldStateMachines = asked.clone();

    assert_eq!(issues, Vec::<String>::new());

    let told: Vec<String> = loaded.reconcile(&definitions, &[], &StateKeyChanges::default());
    let state: String = loaded.get(id).expect("its row").state.clone();
    let requests: Vec<String> = loaded
      .take_requests()
      .into_iter()
      .map(|request| request.state)
      .collect();

    (told, state, requests)
  };
  let renamed: &str = "\
[quest.fetch]
starts.asked = { if = fact.met, to = look }
states.look.transitions.found = { if = fact.opened, to = done }
";

  assert_eq!(
    load(&format!("{renamed}former.search = look\n")),
    (Vec::new(), String::from("look"), vec![String::from("look")])
  );
  assert_eq!(
    load(renamed),
    (
      vec![
        String::from("Quest 'fetch' is cancelled: it has no state 'search' any more"),
        String::from("Quest 'fetch' does not enter 'search', a state it no longer has"),
      ],
      String::from("cancelled"),
      Vec::new()
    )
  );
}

#[test]
fn a_load_can_tell_that_a_quest_or_a_state_machine_beside_it_changed() {
  let (definitions, _) = read(&format!(
    "{FETCH}[state_machine.door]\ninitial = shut\nautostart = true\nstates.shut.final = true\n"
  ));

  for name in ["door", "fetch"] {
    let index: u32 = definitions.get_key_space().find_index(name).expect("its index");

    assert!(definitions.get_key_space().find_fingerprint(index).is_some(), "{name}");
  }
}

#[test]
fn refuses_objectives_that_cannot_be_done_or_lead_nowhere() {
  for (state, problem) in [
    (
      "a.next = done",
      "states.a.next: waits for objectives, and the state has none",
    ),
    (
      "a.target = object.zat_guide\na.objectives.b = { done = { if = fact.met } }\na.next = done",
      "states.a.target: stands beside 'objectives'",
    ),
    (
      "a.target = fact.met\na.transitions.b = { if = fact.met, to = done }",
      "states.a.target: names the fact 'met', which holds no object",
    ),
    (
      "a.objectives.b = { done = { if = fact.met } }\na.next = dne",
      "states.a.next: the quest has no state 'dne'; did you mean 'done'?",
    ),
    (
      "a.objectives.b = { done = { if = health(actor) < 1 } }\na.next = done",
      "states.a.objectives.b.done: may miss what it waits for",
    ),
    (
      "a.objectives.b = { done = { on = death, after = 5 } }\na.next = done",
      "states.a.objectives.b.done: waits for more than one thing",
    ),
    (
      "a.enter = stagger(param.subject)\na.transitions.b = { if = fact.met, to = done }",
      "states.a.enter.1.object: nothing here is started with 'param.subject'",
    ),
    (
      "a.target = zat_guide\na.transitions.b = { if = fact.met, to = done }",
      "states.a.target: 'zat_guide' is no target: write a fact that holds an object as 'fact.<name>'",
    ),
    (
      "a.transitions.b = { if = fact.met, to = done }\ndone.target = object.zat_guide",
      "states.done.target: is of an ending",
    ),
    (
      "a.objectives.b = { done = { if = fact.met } }",
      "never leaves its state 'a'",
    ),
    (
      "a.objectives.b.target = object.zat_guide\na.next = done",
      "states.a.objectives.b.done: waits for nothing",
    ),
    (
      "a.transitions.b = { if = fact.met, to = done }\ndone.objectives.c = { done = { if = fact.met } }",
      "states.done.objectives: is of an ending",
    ),
    (
      "a.transitions.b = { if = fact.met, to = done }\ndone.next = a",
      "states.done.next: is of an ending",
    ),
    (
      "a.transitions.b = { after = 5, if = health(actor) < 1, to = failed }\na.objectives.c = { done = { after = 5 } }\na.next = done",
      "states.a.transitions.b: may miss what it waits for",
    ),
    (
      "a.objectives.b = { done = { changed = } }\na.next = done",
      "states.a.objectives.b.done: waits for nothing",
    ),
  ] {
    let (_, issues) = read(&format!(
      "[quest.q]\nstarts.met = {{ if = fact.met, to = a }}\nstarts.opened = {{ if = fact.opened, to = done }}\n\n[quest.q.states]\n{state}\n"
    ));

    assert!(issues.len() == 1 && issues[0].contains(problem), "{state}: {issues:?}");
  }
}

#[test]
fn a_mod_adds_an_objective_to_a_state_and_changes_what_completes_another() {
  const PLACE: &str = "\
[quest.place]
starts.asked = { if = fact.met, to = place }

[quest.place.states]
place.objectives.first = { target = object.zat_first, done = { if = fact.opened } }
place.objectives.second = { done = { on = death } }
place.next = done
";
  const PATCH: &str = "\
[fact.mod.found]

![quest.place.states]
place.objectives.first.done = { if = fact.mod.found }
place.objectives.mod_third = { target = object.zat_third, done = { if = fact.mod.found } }
";
  let (state_machines, issues) = read_patched(PLACE, PATCH);

  assert_eq!(issues, Vec::<String>::new());

  let quest: &DeclaredStateMachine = state_machines.iter().next().expect("the quest").1;
  let completions: Vec<(&str, Option<String>)> = quest
    .transitions
    .iter()
    .filter_map(|transition| {
      Some((
        transition.objective.as_deref()?,
        transition
          .condition
          .as_ref()
          .map(|condition| String::from(condition.get_text())),
      ))
    })
    .collect();
  let found: Option<String> = Some(String::from("fact.mod.found"));

  assert_eq!(
    completions,
    [("first", found.clone()), ("second", None), ("mod_third", found)]
  );

  let targets: Vec<Option<String>> = quest
    .find_state("place")
    .expect("a state")
    .objectives
    .iter()
    .map(|objective| objective.target.as_ref().map(QuestTarget::to_string))
    .collect();

  assert_eq!(
    targets,
    [
      Some(String::from("object.zat_first")),
      None,
      Some(String::from("object.zat_third"))
    ]
  );
}

#[test]
fn refuses_rewards_where_no_quest_ends() {
  for (fields, problem) in [
    (
      "search.transitions.near = { if = fact.met, to = bring, rewards.money = 5 }\nbring.transitions.end = { to = done }",
      "states.search.transitions.near.rewards: are paid as the quest ends, and 'bring' is no ending: give them by 'do'",
    ),
    (
      "\n[state_machine.door]\ninitial = a\nautostart = true\nstates.b.final = true\n\
       states.a.transitions.open = { if = fact.met, to = b, rewards.money = 5 }",
      "states.a.transitions.open.rewards: are of a quest alone: give them by 'do'",
    ),
  ] {
    let issues: Vec<String> = read_issues(fields);

    assert!(
      issues.iter().any(|issue| issue.contains(problem)),
      "{problem}: {issues:?}"
    );
  }
}

#[test]
fn a_mod_changes_a_reward_and_adds_another() {
  let (state_machines, issues) = read_patched(
    &format!("{FETCH}[quest.thanks]\nstarts.at_once = {{ to = done }}\nrewards.money = 500\n"),
    "![quest.thanks]\nrewards.money = 4500\nrewards.items.key = { item = key, count = 2 }\n",
  );

  // These tests read no kind that declares entities.
  assert_eq!(
    issues,
    ["[quest.thanks] rewards.items.key.item: nothing declares [entity.key]"]
  );

  let (_, quest) = state_machines
    .iter()
    .find(|(_, it)| it.name == "thanks")
    .expect("the quest");
  let rewards: Vec<String> = quest.list_rewards().map(ToString::to_string).collect();

  assert_eq!(rewards, ["4500 money", "2 key"]);
}

#[test]
fn a_transition_pays_nothing_by_0_money_and_what_the_quest_pays_once_a_mod_removes_its_own() {
  const SOLD: &str = "[quest.sale]\nrewards.money = 500\nstarts.sold = { if = fact.met, to = done, rewards.money = 90 }\n\
    starts.given = { if = fact.opened, to = done }\n";

  for (patch, paid) in [
    ("starts.sold.rewards.money = 70", "70 money"),
    ("starts.sold.rewards.money = 0", ""),
    ("!starts.sold.rewards", "500 money"),
  ] {
    let (state_machines, issues) = read_patched(SOLD, &format!("![quest.sale]\n{patch}\n"));
    let (_, quest) = state_machines.iter().next().expect("the quest");
    let sold = quest
      .transitions
      .iter()
      .find(|it| it.name == "sold")
      .expect("the transition");
    let rewards: Vec<String> = quest.get_rewards(sold).iter().map(ToString::to_string).collect();

    assert_eq!(issues, Vec::<String>::new(), "{patch}");
    assert_eq!(rewards.join(", "), paid, "{patch}");
  }
}
