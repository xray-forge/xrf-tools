//! Report of `time-to-kill`.

use xrf_game_objects::EntityName;
use xrf_game_state::{ShotsToKill, TimeToKillRow, TimeToKillTable, TimeToKillZone};

use crate::run::headless::game_run_time_to_kill::GameRunTimeToKill;

fn write(is_json: bool) -> String {
  let table: TimeToKillTable = TimeToKillTable {
    target: EntityName::new("actor"),
    visual: None,
    rows: vec![TimeToKillRow {
      weapon: EntityName::new("wpn_ak74"),
      ammo: EntityName::new("ammo_fmj"),
      worn: vec![EntityName::new("outfit"), EntityName::new("helmet")],
      pellets: 1,
      power: 0.25,
      armor_piercing: 0.5,
      zones: vec![TimeToKillZone {
        zone: Some(String::from("head")),
        fewest: Some(ShotsToKill {
          hits: 4,
          shots: 4,
          seconds: 0.375,
          reloads: 0,
        }),
        most: None,
      }],
    }],
  };
  let mut output: Vec<u8> = Vec::new();

  GameRunTimeToKill::write_report(&table, &mut output, is_json).expect("the report is written");

  String::from_utf8(output).expect("the report is text")
}

#[test]
fn writes_a_line_for_each_gun_and_round() {
  assert_eq!(
    write(false),
    "\
actor, wearing outfit, helmet
weapon    ammo      power  piercing  head
wpn_ak74  ammo_fmj  0.250  0.500     4 in 0.38s - never
"
  );
}

#[test]
fn writes_the_report_as_json_with_null_where_a_bone_is_never_harmed() {
  let written: serde_json::Value = serde_json::from_str(&write(true)).expect("the report is JSON");
  let row: &serde_json::Value = &written["rows"][0];

  assert_eq!(written["target"], "actor");
  assert_eq!(row["armorPiercing"], 0.5);
  assert_eq!(row["worn"], serde_json::json!(["outfit", "helmet"]));
  assert_eq!(
    row["zones"],
    serde_json::json!([{
      "zone": "head",
      "fewest": { "hits": 4, "shots": 4, "seconds": 0.375, "reloads": 0 },
      "most": null,
    }])
  );
}
