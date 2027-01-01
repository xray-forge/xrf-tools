use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry, PlacementKey, StoryId};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{LEVEL, NEXT_LEVEL, record, state};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_server::wait_line;
use crate::read::find::game_find_read::GameFindRead;
use crate::read::find::game_find_report::GameFindReport;
use crate::read::game_read::GameRead;
use crate::tests::fixtures::ServerConsole;

struct Field {
  state: GameState,
  artefact: ObjectId,
  far: ObjectId,
  trader: ObjectId,
}

fn field() -> Field {
  let mut state: GameState = state();
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let artefact: ObjectId = objects
    .create(
      ObjectRecord {
        entity: EntityName::new("af_medusa"),
        ..record(
          String::from("medusa_on_the_bridge"),
          "af_medusa",
          Vec3::new(30.0, 0.0, 0.0),
        )
      },
      Some(*LEVEL),
    )
    .expect("a slot");
  let far: ObjectId = objects
    .create(
      record(String::from("stalker_far"), "stalker", Vec3::new(0.0, 0.0, 5.0)),
      Some(*NEXT_LEVEL),
    )
    .expect("a slot");
  let trader: ObjectId = objects
    .create(
      ObjectRecord {
        entity: EntityName::new("zat_trader"),
        placement: Some(PlacementKey::new(Some("hilltop"), "trader").expect("a key")),
        story_id: Some(StoryId::new("zat_a2_barman")),
        ..record(String::from("trader"), "stalker", Vec3::new(9.0, 1.0, 9.0))
      },
      Some(*NEXT_LEVEL),
    )
    .expect("a slot");

  objects.bring_online(ObjectId::of_index(2), 0);

  Field {
    state,
    artefact,
    far,
    trader,
  }
}

fn find(state: GameState, text: &str, rows: usize) -> GameFindReport {
  GameFindRead {
    text: String::from(text),
    rows,
  }
  .read(&LoopStepper::new(Duration::from_millis(10), state))
}

fn list_ids(report: &GameFindReport) -> Vec<ObjectId> {
  report.rows.iter().map(|row| row.id).collect()
}

#[test]
fn finds_by_name_ignoring_case_nearest_the_actor_first() {
  let report: GameFindReport = find(field().state, "STALKER_1", GameFindRead::ROWS);
  let names: Vec<&str> = report.rows.iter().map(|row| row.name.as_str()).collect();
  let distances: Vec<Option<f32>> = report.rows.iter().map(|row| row.distance_m).collect();

  assert_eq!(
    names,
    [
      "stalker_1",
      "stalker_10",
      "stalker_11",
      "stalker_12",
      "stalker_13",
      "stalker_14",
      "stalker_15",
      "stalker_16",
      "stalker_17",
      "stalker_18",
      "stalker_19"
    ]
  );
  assert_eq!(distances[0], Some(20.0));
  assert_eq!(distances[1], Some(200.0));
  assert_eq!(report.more_matched, 0);
  assert_eq!(report.actor_level.as_deref(), Some("shore"));
}

#[test]
fn finds_by_entity_placement_key_story_id_and_id() {
  let Field { artefact, trader, .. } = field();

  assert_eq!(list_ids(&find(field().state, "AF_Medusa", 50)), [artefact], "by entity");
  assert_eq!(
    list_ids(&find(field().state, &artefact.to_string(), 50)),
    [artefact],
    "by id, which no name, entity, key or story id holds"
  );

  let told: GameFindReport = find(field().state, "A2_barman", 50);

  assert_eq!(list_ids(&told), [trader], "by story id");
  assert_eq!(
    list_ids(&find(field().state, "hilltop.trader", 50)),
    [trader],
    "by placement key"
  );
  assert_eq!(told.rows[0].level.as_deref(), Some("hilltop"));
  assert_eq!(told.rows[0].placement.as_deref(), Some("hilltop.trader"));
  assert!(!told.rows[0].is_on_actor_level && told.rows[0].distance_m.is_none());
  assert_eq!(told.rows[0].story_id.as_deref(), Some("zat_a2_barman"));
  assert!(find(field().state, "no_such_thing", 50).rows.is_empty());
}

#[test]
fn lists_the_actors_level_nearest_first_then_the_other_levels_in_id_order() {
  let Field { state, far, .. } = field();
  let report: GameFindReport = find(state, "stalker", 200);
  let ids: Vec<ObjectId> = list_ids(&report);

  assert_eq!(ids.len(), 51);
  assert_eq!(
    ids[..4],
    [
      ObjectId::of_index(0),
      ObjectId::of_index(1),
      ObjectId::of_index(2),
      ObjectId::of_index(3)
    ]
  );
  assert_eq!(ids.last(), Some(&far));
  assert!(
    report.rows[..50]
      .iter()
      .all(|row| row.is_on_actor_level && row.distance_m.is_some())
  );
  assert!(
    report.rows[..50]
      .windows(2)
      .all(|pair| pair[0].distance_m <= pair[1].distance_m)
  );
  assert!(report.rows[2].is_online, "stalker 2 is online");
  assert!(!report.rows[1].is_online);
}

#[test]
fn bounds_the_rows_and_says_how_many_more_matched() {
  let ten: GameFindReport = find(field().state, "stalker", 10);

  assert_eq!(ten.rows.len(), 10);
  assert_eq!(ten.more_matched, 41);
  assert_eq!(
    ten.describe().last().map(String::as_str),
    Some("41 more matched: ask for more rows, as find stalker <count>")
  );

  let none: GameFindReport = find(field().state, "stalker", 0);

  assert!(none.rows.is_empty());
  assert_eq!(none.more_matched, 51);
}

#[test]
fn writes_the_report_in_camel_case_every_field_present_positions_and_distances_in_metres() {
  let Field { state, trader, .. } = field();
  let report: Value = serde_json::to_value(find(state, "r", 200)).expect("JSON");
  let rows: &Vec<Value> = report["rows"].as_array().expect("a list");
  let near: &Value = &rows[0];
  let elsewhere: &Value = rows
    .iter()
    .find(|row| row["id"] == json!(trader.get_raw()))
    .expect("the trader");
  let keys = |value: &Value| -> Vec<String> { value.as_object().expect("an object").keys().cloned().collect() };

  assert_eq!(keys(&report), ["actorLevel", "moreMatched", "rows", "text"]);
  assert_eq!(
    keys(near),
    [
      "distanceM",
      "entity",
      "id",
      "isOnActorLevel",
      "isOnline",
      "level",
      "name",
      "placement",
      "positionM",
      "storyId"
    ]
  );
  assert_eq!(keys(near), keys(elsewhere), "the same fields on another level");
  assert!(elsewhere["distanceM"].is_null() && near["storyId"].is_null());
  assert_eq!(elsewhere["positionM"], json!([9.0, 1.0, 9.0]));
  assert_eq!(elsewhere["storyId"], "zat_a2_barman");
  assert_eq!(report["actorLevel"], "shore");
}

#[test]
fn answers_the_console_a_row_a_line_from_the_running_game() {
  let Field { state, artefact, .. } = field();
  let mut console: ServerConsole = ServerConsole::over(state);
  let answer: ConsoleAnswer = wait_line(&mut console.ask("find medusa"));

  assert_eq!(
    answer,
    ConsoleAnswer::succeed(vec![format!(
      "{artefact} medusa_on_the_bridge: af_medusa, online, 30.0 m off"
    )])
  );
}

#[test]
fn finds_an_entity_by_the_spelling_of_configs_and_by_its_own() {
  let rounds: ObjectRecord = record(String::from("rounds"), "ammo_5_45x39_fmj", Vec3::ZERO);
  let vest: ObjectRecord = record(String::from("armor"), "my_mod.vest", Vec3::ZERO);
  let is_found = |record: &ObjectRecord, text: &str| {
    GameFindRead::is_match(ObjectId::of_index(1), record, text, &EntityName::of_section(text), None)
  };

  assert!(is_found(&rounds, "ammo_5.45"));
  assert!(is_found(&rounds, "Ammo_5_45X39"));
  assert!(is_found(&rounds, "ROUND"));
  assert!(!is_found(&rounds, "ammo_9"));
  assert!(is_found(&vest, "My_Mod.Vest"));
  assert!(!is_found(&vest, "my_mod_vest"));
}
