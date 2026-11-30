use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_alife::{AlifeScheduleReport, AlifeStatus, AlifeSwitchReport};
use xrf_game_objects::ObjectId;

use crate::read::alife::game_alife_lists::GameAlifeLists;
use crate::read::alife::game_alife_near_object::GameAlifeNearObject;
use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;
use crate::read::alife::game_alife_reading::GameAlifeReading;
use crate::read::alife::game_alife_report::GameAlifeReport;

/// Where A-Life stands with its next update 1.5 s away, its switch having swept at tick 40.
fn status() -> AlifeStatus {
  AlifeStatus {
    objects: 12,
    online: 3,
    squads: 1,
    members: 2,
    online_distance: 150.0,
    offline_distance: 160.0,
    until_update: Duration::from_millis(1_500),
    last_switch: AlifeSwitchReport {
      tick: Some(40),
      swept: 12,
      went_online: 3,
      went_offline: 0,
    },
    last_schedule: AlifeScheduleReport::default(),
  }
}

#[test]
fn names_distances_in_metres_and_ids_as_inspect_takes_them() {
  // Slot 5 in its third generation: the plain number `inspect` takes is the slot and generation packed.
  let id: ObjectId = ObjectId::new(5, 2).expect("an id");
  let report: GameAlifeReport = GameAlifeReport {
    status: status(),
    lists: Some(GameAlifeLists {
      objects: vec![GameAlifeNearObject {
        id,
        section: String::from("stalker"),
        name: String::from("zat_stalker"),
        distance: 12.5,
        since: 40,
      }],
      squads: vec![GameAlifeNearSquad {
        id: ObjectId::of_index(7),
        name: String::from("zat_squad"),
        online: 2,
        members: 2,
        smart: None,
        distance: 30.0,
      }],
    }),
  };
  let reading: Value = serde_json::to_value(GameAlifeReading::of(&report)).expect("JSON");

  assert_eq!(
    reading["lists"]["objects"][0],
    json!({
      "id": id.get_raw(),
      "section": "stalker",
      "name": "zat_stalker",
      "distanceM": 12.5,
      "onlineSinceTick": 40,
    })
  );
  assert_eq!(reading["lists"]["objects"][0]["id"], 8_589_934_597_u64);
  assert_eq!(reading["lists"]["squads"][0]["id"], 7);
  assert_eq!(reading["lists"]["squads"][0]["smart"], Value::Null);
  assert_eq!(reading["status"]["untilUpdateMs"], 1_500);
  assert_eq!(reading["status"]["onlineDistanceM"], 150.0);
  assert_eq!(reading["status"]["switchTick"], 40);
  assert_eq!(reading["status"]["scheduleTick"], Value::Null);
  assert_eq!(
    reading["listsAbsent"],
    Value::Null,
    "present, null while the lists are measured"
  );
}

#[test]
fn says_why_the_lists_are_empty_where_the_player_has_no_record() {
  let report: GameAlifeReport = GameAlifeReport {
    status: status(),
    lists: None,
  };
  let reading: Value = serde_json::to_value(GameAlifeReading::of(&report)).expect("JSON");

  assert_eq!(reading["lists"], serde_json::json!({ "objects": [], "squads": [] }));
  assert_eq!(reading["listsAbsent"], GameAlifeReport::NO_PLAYER);
}
