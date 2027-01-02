//! Quests read from definitions: the states they have unwritten, and what is refused and warned of.

use xrf_game_serialization::StateKeyChanges;

use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;
use crate::logic::wake::logic_moment::LogicMoment;
use crate::tests::state_machine_definitions::read;

const FETCH: &str = "\
[quest.fetch]
starts.asked = { if = met, to = search }
transitions.refused = { on = death, if = subject == actor, to = failed }

[quest.fetch.states]
search.transitions.found = { if = opened, to = done }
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
      "done.transitions.again = { if = met, to = search }",
      "states.done.transitions: leaves a final state, which nothing does",
    ),
    (
      "search.transitions.lost = { if = met, to = serch }",
      "states.search.transitions.lost.to: the quest has no state 'serch'; did you mean 'search'?",
    ),
    (
      "\n[state_machine.fetch]\ninitial = a\nstates.a.final = true",
      "shares its name with a state machine",
    ),
    (
      "\n[rule.move]\nif = met\ndo = enter_state(fetch, waiting)",
      "starts the quest 'fetch', which only its own 'starts' do",
    ),
    (
      "\n[rule.move]\nif = met\ndo = start_state_machine(fetch)",
      "starts the quest 'fetch', which only its own 'starts' do",
    ),
    (
      "search.transitions.back = { if = met, to = waiting }",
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
      "[quest.a]\nstates.b.transitions.c = { if = met, to = done }",
      "never starts: write what starts it under 'starts'",
    ),
    (
      "[quest.a]\nstarts.met = { if = met, to = b }\nstates.b.enter = set_fact(opened)",
      "never ends: no transition leads to 'done', 'failed' or 'cancelled'",
    ),
    (
      "[quest.a]\nstarts.met = { if = met, to = b }\nstarts.opened = { if = opened, to = done }\n\
       states.b.enter = set_fact(opened)",
      "never leaves its state 'b': lead it to 'done', 'failed' or 'cancelled'",
    ),
    (
      "[quest.a]\nstarts.met = { if = met, to = done }\nstates.failed.enter = set_fact(opened)",
      "has a state 'failed' that nothing leads to",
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
starts.asked = { if = met, to = look }
states.look.transitions.found = { if = opened, to = done }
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
