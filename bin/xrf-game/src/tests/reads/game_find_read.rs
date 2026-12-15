use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopSession, LoopStepper};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{LEVEL, player_id, record, start_loop, state};
use xrf_game_wire::GameReadSubject;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::console::game_console::GameConsole;
use crate::read::find::game_find_read::GameFindRead;
use crate::read::find::game_find_report::GameFindReport;
use crate::read::game_read::GameRead;
use crate::tests::fixtures::{console, run_line, wait_line};
use crate::view::game_camera_manager::GameCameraManager;

/// Level the actor is not on.
const ELSEWHERE: u8 = 7;

/// Test field with an artefact 30 m along `+x` on the actor level, a stalker and a story-id trader on another level,
/// and stalker 2 online.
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
        section: String::from("af_medusa"),
        ..record(
          String::from("medusa_on_the_bridge"),
          ClsId::Artefact,
          Vec3::new(30.0, 0.0, 0.0),
          900,
        )
      },
      Some(LEVEL),
    )
    .expect("a slot");
  let far: ObjectId = objects
    .create(
      record(
        String::from("stalker_far"),
        ClsId::AiStlS,
        Vec3::new(0.0, 0.0, 5.0),
        901,
      ),
      Some(ELSEWHERE),
    )
    .expect("a slot");
  let trader: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from("zat_trader"),
        story_id: Some(4242),
        ..record(String::from("trader"), ClsId::AiStlS, Vec3::new(9.0, 1.0, 9.0), 902)
      },
      Some(ELSEWHERE),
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

/// Finds `text` in `state`, at most `rows` results.
fn find(state: GameState, text: &str, rows: usize) -> GameFindReport {
  GameFindRead {
    text: String::from(text),
    rows,
  }
  .read(&LoopStepper::new(Duration::from_millis(10), state))
}

/// Returns the ids `report` found, in order.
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
  assert_eq!(report.actor_level, Some(LEVEL));
}

#[test]
fn finds_by_section_class_story_id_and_id() {
  let Field { artefact, trader, .. } = field();

  assert_eq!(
    list_ids(&find(field().state, "AF_Medusa", 50)),
    [artefact],
    "by section"
  );
  assert_eq!(list_ids(&find(field().state, "artefact", 50)), [artefact], "by class");
  assert_eq!(
    list_ids(&find(field().state, &artefact.to_string(), 50)),
    [artefact],
    "by id, which no name, section, class or story id holds"
  );

  let told: GameFindReport = find(field().state, "4242", 50);

  assert_eq!(list_ids(&told), [trader], "by story id");
  assert_eq!(told.rows[0].level, Some(ELSEWHERE));
  assert!(!told.rows[0].is_on_actor_level && told.rows[0].distance_m.is_none());
  assert_eq!(told.rows[0].story_id, Some(4242));
  assert_eq!(told.rows[0].class, "AI_STL_S");
  assert!(find(field().state, "no_such_thing", 50).rows.is_empty());
}

#[test]
fn lists_the_actors_level_nearest_first_then_the_other_levels_in_id_order() {
  let Field { state, far, .. } = field();
  let report: GameFindReport = find(state, "stalker", 200);
  let ids: Vec<ObjectId> = list_ids(&report);

  // Every stalker and the actor (whose section is the field's `stalker`) on its level, then the one elsewhere.
  assert_eq!(ids.len(), 52);
  // Stalker 0 stands where the actor does, the lower id first.
  assert_eq!(
    ids[..4],
    [
      ObjectId::of_index(0),
      player_id(),
      ObjectId::of_index(1),
      ObjectId::of_index(2)
    ]
  );
  assert_eq!(ids.last(), Some(&far));
  assert!(
    report.rows[..51]
      .iter()
      .all(|row| row.is_on_actor_level && row.distance_m.is_some())
  );
  assert!(
    report.rows[2..51]
      .windows(2)
      .all(|pair| pair[0].distance_m <= pair[1].distance_m)
  );
  assert!(report.rows[3].is_online, "stalker 2 is online");
  assert!(!report.rows[2].is_online);
}

#[test]
fn bounds_the_rows_and_says_how_many_more_matched() {
  let ten: GameFindReport = find(field().state, "stalker", 10);

  assert_eq!(ten.rows.len(), 10);
  assert_eq!(ten.more_matched, 42);
  assert_eq!(
    ten.describe().last().map(String::as_str),
    Some("42 more matched: ask for more rows, as find stalker <count>")
  );

  let none: GameFindReport = find(field().state, "stalker", 0);

  assert!(none.rows.is_empty());
  assert_eq!(none.more_matched, 52);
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
      "class",
      "distanceM",
      "id",
      "isOnActorLevel",
      "isOnline",
      "level",
      "name",
      "positionM",
      "section",
      "storyId"
    ]
  );
  assert_eq!(keys(near), keys(elsewhere), "the same fields on another level");
  assert!(elsewhere["distanceM"].is_null() && near["storyId"].is_null());
  assert_eq!(elsewhere["positionM"], json!([9.0, 1.0, 9.0]));
  assert_eq!(elsewhere["storyId"], 4242);
  assert_eq!(report["actorLevel"], LEVEL);
}

#[test]
fn refuses_a_missing_text_and_a_count_the_bridge_refuses_too_in_the_lines_words() {
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let many: GameReadSubject = GameReadSubject::Find {
    text: String::from("stalker"),
    rows: Some(GameReadSubject::MOST_ROWS + 1),
  };

  assert!(many.check().is_some(), "the bridge refuses the count");

  for (line, refusal) in [
    ("find", "find needs its text: find <text> [count]"),
    ("find stalker 201", "count is 201, past its bounds 0 to 200"),
  ] {
    assert_eq!(
      wait_line(&mut run_line(&mut console, None, &camera_manager, line)),
      ConsoleAnswer::fail(refusal),
      "{line}"
    );
  }

  assert!(wait_line(&mut run_line(&mut console, None, &camera_manager, "find stalker many")).is_failed);
  assert!(
    wait_line(&mut run_line(
      &mut console,
      None,
      &camera_manager,
      "find stalker 5 more"
    ))
    .is_failed
  );
}

#[test]
fn answers_the_console_a_row_a_line_from_the_running_game() {
  let Field { state, artefact, .. } = field();
  let game: GameLoop<GameState> = start_loop(state, LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let answer: ConsoleAnswer = wait_line(&mut run_line(
    &mut console(),
    Some(&game),
    &camera_manager,
    "find medusa",
  ));

  assert_eq!(
    answer,
    ConsoleAnswer::succeed(vec![format!(
      "{artefact} medusa_on_the_bridge: af_medusa, class ARTEFACT, 30.0 m off"
    )])
  );
}
