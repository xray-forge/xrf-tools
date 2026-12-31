//! Scenarios played on a tree: what passes, what fails and what the report tells of it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_graph::{LevelGraph, LevelGraphVertex};
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_game_server::hosted_tree;
use crate::fixtures::fixture_saves::test_build;
use crate::scenario::game_scenario_mismatch::GameScenarioMismatch;
use crate::scenario::game_scenario_mismatch_cause::GameScenarioMismatchCause;
use crate::scenario::game_scenario_play::GameScenarioPlay;
use crate::scenario::game_scenario_played::GameScenarioPlayed;
use crate::scenario::game_scenario_report::GameScenarioReport;
use crate::scenario::game_scenario_runner::GameScenarioRunner;
use crate::tests::session::fixtures::level_files;

const DEFINITIONS: &str = "\
[level.shore]

[fact.robbed]
type = boolean

[fact.thief]
type = entity

[creature.actor]
type = actor

[creature_inventory.actor]
max_weight = 50

[entity.actor]
creature = actor
inventory = actor

[item.medkit]
type = consumable
weight = 1
cost = 1

[entity.medkit]
item = medkit

[placement.shore.player]
entity = actor
position = 0, 0, 0

[placement.shore.kit]
entity = medkit
position = 1, 0, 1

[entity.crate]
";

const SCENARIOS: &str = "\
[scenario.passing]
ticks = 250
objects.kit = shore.kit
objects.hero = shore.player
script.give.tick = 50
script.give.do.1 = { action = give_item, entity = hero, item = medkit }
script.mark.tick = 120
script.mark.do.1 = { action = set_fact, fact = thief, value = kit }
expect.empty = { when = always, tick = 50, if = item_count(hero, medkit) == 0 }
expect.given = { when = at, tick = 51, if = item_count(hero, medkit) == 1 }
expect.marked = { when = by, from = 100, if = thief == kit }
expect.unrobbed = { when = never, if = robbed }

[scenario.level_object]
ticks = 1
objects.box = shore.box
expect.known = { when = at, if = box != none and box != actor }

[scenario.lost_object]
ticks = 1
objects.box = shore.bax
expect.unrobbed = { when = never, if = robbed }

[scenario.lost_volume]
ticks = 1
expect.away = { when = never, if = in_volume(actor, camp) }

[scenario.failing]
ticks = 20
objects.kit = shore.kit
script.heal.tick = 5
script.heal.do.1 = { action = set_health, entity = kit, health = 1 }
script.rob.tick = 9
script.rob.do.1 = { action = set_fact, fact = robbed }
expect.unrobbed = { when = never, if = robbed }
expect.rich = { when = by, tick = 12, if = item_count(actor, medkit) > 0 }
";

/// Writes the tree of the scenarios' game.
fn tree(name: &str) -> PathBuf {
  let graph: Vec<u8> = LevelGraph {
    vertices: vec![LevelGraphVertex {
      position: Vec3::ZERO,
      kind: [0; 4],
      edges: Vec::new(),
    }],
  }
  .encode()
  .expect("the graph writes");
  let files: Vec<(&str, Vec<u8>)> = level_files()
    .into_iter()
    .chain([
      ("configs/system.ltx", b"[actor]\n".to_vec()),
      ("definitions/levels/shore.graph", graph),
      (
        "definitions/levels/shore/placements.ltx",
        b"[placement.shore.box]\nentity = crate\nposition = 2, 0, 2\n".to_vec(),
      ),
      ("definitions/game.ltx", DEFINITIONS.as_bytes().to_vec()),
    ])
    .collect();

  hosted_tree(name, &files)
}

/// Writes `files` in a directory outside that tree.
fn scenario_files(name: &str, files: &[(&str, &str)]) -> PathBuf {
  let files: Vec<(&str, Vec<u8>)> = files
    .iter()
    .map(|(path, text)| (*path, text.as_bytes().to_vec()))
    .collect();

  hosted_tree(&format!("{name}-files"), &files).join("tests")
}

fn open(root: &Path, paths: &[PathBuf]) -> XrfResult<GameScenarioRunner> {
  GameScenarioRunner::open(root, paths, None, Arc::new(create_test_pool(2)), test_build())
}

fn runner(name: &str) -> GameScenarioRunner {
  let scenarios: PathBuf = scenario_files(name, &[("tests/shore/all.ltx", SCENARIOS), ("tests/notes.txt", "[")]);
  // The same file by another path, which is read once.
  let file: PathBuf = scenarios.join("shore").join("..").join("shore").join("all.ltx");

  open(&tree(name), &[scenarios, file]).expect("the tree opens")
}

#[test]
fn passes_a_scenario_whose_script_is_taken_and_whose_expectations_are_met_in_both_plays() {
  let report: GameScenarioReport = runner("scenario-passing").run("passing");

  assert_eq!(report.to_string(), "passed passing: 250 ticks");
  assert!(report.is_passed);
  assert_eq!(
    report
      .expectations
      .iter()
      .map(|expectation| (expectation.name.as_str(), expectation.tick))
      .collect::<Vec<_>>(),
    [("empty", 50), ("given", 51), ("marked", 121), ("unrobbed", 250)]
  );
}

#[test]
fn fails_a_scenario_with_each_refused_action_and_the_values_of_each_expectation_not_met() {
  let report: GameScenarioReport = runner("scenario-failing").run("failing");

  assert!(!report.is_passed);
  assert_eq!(report.mismatch, None);
  assert_eq!(report.error, None);

  let text: String = report.to_string();
  let lines: Vec<&str> = text.lines().collect();

  assert_eq!(lines.len(), 4, "{text}");
  assert_eq!(lines[0], "failed failing: 20 ticks");
  assert!(
    lines[1].starts_with("  script.heal at tick 5: 'action = set_health, entity = kit, health = 1' was refused: "),
    "{text}"
  );
  assert_eq!(lines[2], "  expect.unrobbed at tick 10: 'robbed': robbed reads true");
  assert_eq!(
    lines[3],
    "  expect.rich at tick 12: 'item_count(actor, medkit) > 0': item_count(actor, medkit) > 0 reads 0"
  );
}

#[test]
fn names_an_object_of_the_level_s_own_files_and_fails_for_an_object_or_a_volume_that_is_not_there() {
  let runner: GameScenarioRunner = runner("scenario-names");

  assert_eq!(runner.run("level_object").to_string(), "passed level_object: 1 ticks");

  for (name, reason) in [
    ("lost_object", "no object of the placement 'shore.bax'"),
    (
      "lost_volume",
      "[scenario.lost_volume] asks for the volume 'camp', which no level has",
    ),
  ] {
    let report: GameScenarioReport = runner.run(name);

    assert!(!report.is_passed);
    assert!(
      report.error.as_ref().is_some_and(|error| error.contains(reason)),
      "{report}"
    );
  }
}

#[test]
fn finds_the_tick_where_the_second_play_differs_and_whether_a_load_made_it() {
  let runner: GameScenarioRunner = runner("scenario-differing");
  let mut play: GameScenarioPlay = runner.open_play("passing").expect("the game opens");
  let mut played: GameScenarioPlayed = play.play(&mut GameScenarioReport::default()).expect("the game plays");

  assert_eq!(play.replay(&played), None);

  let last = played.digests.remove(&250).expect("the digests of the end");
  let middle = played.digests.insert(200, last).expect("the digests on the way");
  let found: GameScenarioMismatch = play.replay(&played).expect("a difference");

  assert_eq!((found.tick, found.cause), (200, GameScenarioMismatchCause::Step));
  assert!(found.fields.contains(&String::from("tick")), "{found:?}");

  played.digests.insert(1, middle);

  let found: GameScenarioMismatch = play.replay(&played).expect("a difference");

  assert_eq!((found.tick, found.cause), (1, GameScenarioMismatchCause::SaveLoad));
}

#[test]
fn opens_no_run_whose_files_would_leave_something_unchecked() {
  const GOOD: &str = "[scenario.good]\nticks = 1\nexpect.unrobbed = { when = never, if = robbed }\n";

  let root: PathBuf = tree("scenario-refused");
  let refuse = |name: &str, files: &[(&str, &str)]| -> String {
    open(&root, &[scenario_files(name, files)])
      .err()
      .expect("refused")
      .to_string()
  };

  for (name, text, reason) in [
    (
      "scenario-kind",
      GOOD.replace("[scenario.", "[scenaro."),
      "did you mean 'scenario'?",
    ),
    ("scenario-field", format!("{GOOD}expct.robbed = robbed\n"), "expct"),
    (
      "scenario-window",
      GOOD.replace("when = never,", "when = never, form = 1,"),
      "form",
    ),
  ] {
    let error: String = refuse(name, &[("tests/a.ltx", &text)]);

    assert!(error.contains(reason), "{error}");
  }

  assert!(refuse("scenario-twice", &[("tests/a.ltx", GOOD), ("tests/b.ltx", GOOD)]).contains("is declared already"));
  assert!(refuse("scenario-none", &[("tests/notes.txt", "")]).contains("has no '*.ltx' file of scenarios"));
  assert!(
    open(&root, &[root.join("none.ltx")])
      .err()
      .expect("refused")
      .to_string()
      .contains("Scenario file was not read")
  );
}

#[test]
fn selects_every_scenario_or_those_named_and_refuses_an_unknown_name() {
  let runner: GameScenarioRunner = runner("scenario-selected");
  let select = |names: &[&str]| runner.select(&names.iter().map(ToString::to_string).collect::<Vec<_>>());

  assert_eq!(
    select(&[]).expect("all"),
    ["failing", "level_object", "lost_object", "lost_volume", "passing"]
  );
  assert_eq!(select(&["passing"]).expect("one"), ["passing"]);
  assert!(
    select(&["pasing"])
      .expect_err("unknown")
      .to_string()
      .contains("no scenario is named 'pasing'; did you mean 'passing'?")
  );
}

#[test]
fn tells_where_the_second_play_differs_and_why_a_game_broke_off() {
  let mut report: GameScenarioReport = GameScenarioReport {
    name: String::from("walk"),
    ticks: 300,
    mismatch: Some(GameScenarioMismatch {
      tick: 200,
      fields: vec![String::from("world.stores.movers"), String::from("world.stores.bodies")],
      cause: GameScenarioMismatchCause::Step,
      error: None,
    }),
    ..GameScenarioReport::default()
  }
  .judged();

  assert!(!report.is_passed);
  assert_eq!(
    report.to_string(),
    "failed walk: 300 ticks\n  the second play differs at tick 200, in world.stores.movers, world.stores.bodies"
  );

  report.mismatch = None;
  report.error = Some(String::from("the level is gone"));

  assert_eq!(
    report.judged().to_string(),
    "failed walk: 300 ticks\n  the game did not open or broke off: the level is gone"
  );
}
