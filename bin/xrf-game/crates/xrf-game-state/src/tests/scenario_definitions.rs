//! Scenarios read for a game: what they hold, and what is refused as they load.

use crate::fixtures::definition_fixtures::{list_issues, read_definitions, read_scenarios};
use crate::scenario::scenario_definition::ScenarioDefinition;
use crate::scenario::scenario_definitions::ScenarioDefinitions;
use crate::scenario::scenario_timing::ScenarioTiming;

const WORLD: &str = "\
[level.zaton]

[fact.robbed]
type = boolean

[fact.thief]
type = entity

[creature.wolf]
type = monster

[entity.wolf]
creature = wolf

[placement.zaton.grey]
entity = wolf
position = 0, 0, 0
";

const OTHER: &str = "\
[scenario.other]
ticks = 1
objects.alpha = zaton.grey
expect.kept = { when = always, if = not robbed }

";

const SCENARIO: &str = "\
[scenario.hunt]
ticks = 200
objects.wolf = zaton.grey
script.wound.tick = 10
script.wound.do.1 = { action = set_health, entity = wolf, health = 0.5 }
script.rob.do.1 = { action = set_fact, fact = robbed }
script.rob.do.2 = { action = set_fact, fact = thief, value = wolf }
expect.wounded = { when = by, tick = 20, if = health(wolf) < 0.6 }
expect.alive = { when = always, if = is_alive(wolf) }
";

fn read(scenarios: &str) -> (ScenarioDefinitions, Vec<String>) {
  read_scenarios(&format!("{OTHER}{scenarios}"), &read_definitions(WORLD))
}

fn refuse(from: &str, to: &str) -> String {
  assert_eq!(SCENARIO.matches(from).count(), 1, "{from}");

  let (_, issues): (ScenarioDefinitions, Vec<String>) = read(&SCENARIO.replace(from, to));

  assert_eq!(issues.len(), 1, "{to}: {issues:?}");

  issues[0].clone()
}

#[test]
fn reads_a_scenario_with_its_objects_named_in_its_script_and_its_expectations() {
  let (scenarios, issues): (ScenarioDefinitions, Vec<String>) = read(SCENARIO);
  let scenario: &ScenarioDefinition = scenarios.get("hunt").expect("the scenario");

  assert!(issues.is_empty(), "{issues:?}");

  assert_eq!(scenario.objects.0["wolf"], "zaton.grey");
  assert_eq!((scenario.seed, scenario.ticks), (1, 200));
  assert_eq!(
    scenario
      .script
      .iter()
      .map(|(name, step)| (name.as_str(), step.tick, step.r#do.len()))
      .collect::<Vec<_>>(),
    [("wound", 10, 1), ("rob", 0, 2)]
  );
  assert_eq!(scenarios.list_names().collect::<Vec<_>>(), ["hunt", "other"]);
  assert_eq!(scenarios.find_closest("hunts"), Some("hunt"));
}

#[test]
fn refuses_a_scenario_that_could_not_run_or_would_check_nothing() {
  for (from, to, problem) in [
    (
      "tick = 10",
      "tick = 200",
      "script.wound: is at tick 200, and the scenario ends at 200",
    ),
    (
      "tick = 20,",
      "tick = 201,",
      "expect.wounded: is at tick 201, and the scenario ends at 200",
    ),
    (
      "tick = 20,",
      "tick = 20, from = 21,",
      "expect.wounded: is asked from tick 21 to 20",
    ),
    (
      "when = by,",
      "when = at, from = 2,",
      "expect.wounded: holds at one tick, so it takes no 'from'",
    ),
    (
      "is_alive(wolf)",
      "is_alive(alpha)",
      "names 'alpha', an object of another scenario",
    ),
    (
      "entity = wolf",
      "entity = alpha",
      "names 'alpha', an object of another scenario",
    ),
    ("entity = wolf", "entity = thief", "of the entity that a fact holds"),
    ("is_alive(wolf)", "is_alive(bear)", "'bear'"),
    (
      "objects.wolf = zaton.grey",
      "objects.wolf = zaton.grey\nobjects.robbed = zaton.grey",
      "objects.robbed: has a name",
    ),
  ] {
    let issue: String = refuse(from, to);

    assert!(issue.contains(problem), "{to}: {issue}");
  }

  let (_, issues): (ScenarioDefinitions, Vec<String>) = read("[scenario.idle]\nticks = 1\nscript.rest.tick = 0\n");

  assert!(
    issues
      .iter()
      .any(|issue| issue.contains("expect: is missing, so nothing is checked")),
    "{issues:?}"
  );
}

#[test]
fn keeps_scenarios_out_of_the_files_of_a_game_and_everything_else_out_of_theirs() {
  let issues: Vec<String> = list_issues(&format!("{WORLD}{OTHER}"));

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("[scenario.other]: is a test and no part of the game"),
    "{issues:?}"
  );

  let (_, issues): (ScenarioDefinitions, Vec<String>) = read("[fact.fed]\n");

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].contains("[fact.fed]: is not read here"), "{issues:?}");
}

#[test]
fn settles_an_expectation_at_the_first_tick_that_decides_it() {
  for (timing, held, settled) in [
    (ScenarioTiming::At, [true, true, false], (3, false)),
    (ScenarioTiming::At, [false, false, true], (3, true)),
    (ScenarioTiming::By, [false, true, false], (2, true)),
    (ScenarioTiming::By, [false, false, false], (3, false)),
    (ScenarioTiming::Always, [true, false, true], (2, false)),
    (ScenarioTiming::Always, [true, true, true], (3, true)),
    (ScenarioTiming::Never, [false, true, false], (2, false)),
    (ScenarioTiming::Never, [false, false, false], (3, true)),
  ] {
    let first: Option<(u32, bool)> = (1..)
      .zip(held)
      .find_map(|(tick, holds)| Some((tick, timing.settle(tick, 3, holds)?)));

    assert_eq!(first, Some(settled), "{timing:?} {held:?}");
  }
}
