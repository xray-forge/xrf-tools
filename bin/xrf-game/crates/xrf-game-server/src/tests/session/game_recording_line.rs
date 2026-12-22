//! A recording's line form: every command form a line holds reads back as written, the fields a header names and the
//! values a digest holds of them read, and a line of another form, with a field no line has, or a header naming no
//! rules is refused at its line number.

use std::path::PathBuf;
use std::time::Duration;

use xrf_game_contract::{Difficulty, MovementAction, MovementHeading, MovementInputKind, MovementLean, WeaponCommand};
use xrf_game_inventory::{InventoryCommand, ItemPlace};
use xrf_game_movement::{MovementCamera, MovementInput};
use xrf_game_navigation::{PatrolCommand, PatrolRouteType};
use xrf_game_state::{
  GameAttackCommand, GameBlastCommand, GameCommand, GameControl, GameControlCommand, GameKnockdownCommand,
  GameLaunchCommand, GameSpawnCommand, GameTimeCommand, GameWorldCommand,
};
use xrf_math::glam::Vec3;
use xrf_testing::GeneratedResources;

use crate::session::record::game_recorded_digest::GameRecordedDigest;
use crate::session::record::game_recorded_level::{GameRecordedCommand, GameRecordedLevel};
use crate::session::record::game_recording_line::GameRecordingLine;
use crate::session::record::game_replay::GameReplay;

/// The header line every file of these tests begins with.
const HEADER: &str = concat!(
  r#"{"kind":"header","version":1,"spawn":"all","spawn_guid":"e08f2bd6-0991-7e8a-401f-acbc743ded58","seed":7,"#,
  r#""rules":{"difficulty":"stalker"},"mode":"walk","tick_rate":100}"#
);

/// Returns a command line of `command` at tick 5.
fn line(command: GameRecordedCommand) -> GameRecordingLine {
  GameRecordingLine::Command { tick: 5, command }
}

/// Returns the command telling creature 982 `control`.
fn control(control: GameControl) -> GameRecordedCommand {
  GameCommand::Control(GameControlCommand { creature: 982, control })
}

/// Returns every form a command line takes: each control, an inventory change of every kind, and each world command.
fn forms() -> Vec<GameRecordedCommand> {
  let inventory: Vec<InventoryCommand> = vec![
    InventoryCommand::Take { item: 7 },
    InventoryCommand::TakeAll { holder: 8 },
    InventoryCommand::Put { holder: 8, item: 7 },
    InventoryCommand::Move {
      item: 7,
      place: ItemPlace::Slot(3),
    },
    InventoryCommand::Move {
      item: 7,
      place: ItemPlace::Belt,
    },
    InventoryCommand::Drop { item: 7 },
    InventoryCommand::DropActive,
    InventoryCommand::Activate { slot: 2 },
    InventoryCommand::Use { item: 7 },
    InventoryCommand::SetQuick {
      slot: 1,
      section: Some(String::from("medkit")),
    },
    InventoryCommand::SetQuick { slot: 1, section: None },
    InventoryCommand::UseQuick { slot: 1 },
  ];
  let controls: Vec<GameControl> = vec![
    GameControl::Input(MovementInput {
      at: Duration::from_millis(1_250),
      kind: MovementInputKind::Action {
        action: MovementAction::Forward,
        is_pressed: true,
      },
    }),
    GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::ToggleLean(MovementLean::Left),
    }),
    GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::ReleaseAll,
    }),
    GameControl::Face(MovementHeading { yaw: 0.25, pitch: -0.5 }),
    GameControl::Weapon(WeaponCommand::Fire { is_down: true }),
    GameControl::Weapon(WeaponCommand::Reload),
    GameControl::Use,
  ];
  let world: Vec<GameWorldCommand<GameRecordedLevel>> = vec![
    GameWorldCommand::Pose(MovementCamera::looking_at(
      Vec3::new(1.0, 2.0, 3.0),
      Vec3::new(1.0, 2.0, 4.0),
    )),
    GameWorldCommand::Noclip,
    GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: 6.0 }),
    GameWorldCommand::Time(GameTimeCommand::AdvanceTo { time_of_day: 3_600_000 }),
    GameWorldCommand::Patrol(PatrolCommand::Follow {
      object: 7311,
      patrol: String::from("zat_walk"),
      route_type: PatrolRouteType::Stop,
    }),
    GameWorldCommand::Patrol(PatrolCommand::Stop { object: 7311 }),
    GameWorldCommand::ReplaceLevel(GameRecordedLevel {
      level: String::from("hilltop"),
    }),
    GameWorldCommand::Spawn(GameSpawnCommand {
      section: String::from("stalker"),
    }),
    GameWorldCommand::Attack(GameAttackCommand {
      attacker: 7311,
      target: Some(7327),
    }),
    GameWorldCommand::Attack(GameAttackCommand {
      attacker: 7311,
      target: None,
    }),
    GameWorldCommand::Launch(GameLaunchCommand {
      creature: 7311,
      forward: 3.5,
      up: -1.25,
    }),
    GameWorldCommand::Knockdown(GameKnockdownCommand {
      creature: 7311,
      forward: 3.5,
      up: 1.0,
    }),
    GameWorldCommand::Stagger(7311),
    GameWorldCommand::Blast(GameBlastCommand {
      section: String::from("grenade_f1"),
      position: Vec3::new(1.0, 2.0, 3.0),
    }),
    GameWorldCommand::Give {
      owner: 982,
      section: String::from("medkit"),
    },
    GameWorldCommand::SetDifficulty(Difficulty::Veteran),
  ];

  inventory
    .into_iter()
    .map(GameControl::Inventory)
    .chain(controls)
    .map(control)
    .chain(world.into_iter().map(GameCommand::World))
    .collect()
}

/// Writes `lines` to a recording file unique to the test and run, returning its path.
fn write_recording(name: &str, lines: &[&str]) -> PathBuf {
  GeneratedResources::write(&format!("game/lines/{name}.jsonl"), lines.join("\n")).expect("the recording is written")
}

/// Returns why reading the recording of `lines` failed.
fn read_refusal(name: &str, lines: &[&str]) -> String {
  let file: PathBuf = write_recording(name, lines);
  let refusal: String = GameReplay::read(&file)
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  xrf_fs::remove_file(&file).expect("the recording is removed");

  refusal
}

#[test]
fn every_command_form_round_trips_through_a_line() {
  for form in forms() {
    let written: String = serde_json::to_string(&line(form.clone())).expect("a line");
    let read: GameRecordingLine = serde_json::from_str(&written).expect("the line reads back");

    assert_eq!(read, line(form), "{written}");
  }

  // The family, then the creature or the world change: the form converted recordings take.
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Inventory(InventoryCommand::Take {
      item: 7
    }))))
    .expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"inventory":{"take":{"item":7}}}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Inventory(InventoryCommand::TakeAll {
      holder: 8
    }))))
    .expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"inventory":{"take_all":{"holder":8}}}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Inventory(InventoryCommand::Drop {
      item: 7
    }))))
    .expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"inventory":{"drop":{"item":7}}}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Inventory(InventoryCommand::DropActive)))).expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"inventory":"drop_active"}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Use))).expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":"use"}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(GameCommand::World(GameWorldCommand::Noclip))).expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"world":"noclip"}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(GameCommand::World(GameWorldCommand::SetDifficulty(
      Difficulty::Veteran
    ))))
    .expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"world":{"set_difficulty":"veteran"}}}"#
  );

  let file: PathBuf = write_recording("forms", &[HEADER, r#"{"kind":"end","tick":10}"#]);

  assert!(GameReplay::read(&file).is_ok(), "the header and end read");
  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn refuses_a_line_of_the_old_command_form_at_its_line_number() {
  for old in [
    r#"{"kind":"command","tick":220,"command":{"inventory":{"give":{"owner":982,"section":"medkit"}}}}"#,
    r#"{"kind":"command","tick":2158,"command":{"weapon":"reload"}}"#,
    r#"{"kind":"command","tick":3070,"command":{"movement":{"set_camera":{"position":[139.4,-5.7,180.25],"rotation":[0.0,0.0,0.0,1.0]}}}}"#,
    r#"{"kind":"command","tick":840,"command":{"movement":{"face":{"yaw":0.025,"pitch":0.0}}}}"#,
  ] {
    let refusal: String = read_refusal(
      "old",
      &[
        HEADER,
        r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4"}"#,
        old,
      ],
    );

    assert!(refusal.contains("line 3 of the recording"), "{refusal}");
  }
}

#[test]
fn refuses_a_line_with_a_field_no_line_has() {
  let refused: [&str; 6] = [
    concat!(
      r#"{"kind":"header","version":1,"spawn":"all","spawn_guid":"e08f2bd6-0991-7e8a-401f-acbc743ded58","seed":7,"#,
      r#""rules":{"difficulty":"stalker"},"mode":"walk","tick_rate":100,"build":"x"}"#
    ),
    r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4","note":1}"#,
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"weapon":"reload"},"by":"key"}}}"#,
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"inventory":{"take":{"owner":982,"item":7}}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"face":{"yaw":0.0,"pitch":0.0,"roll":0.0}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"world":{"give":{"owner":982,"section":"medkit","count":2}}}}"#,
  ];

  for line in refused {
    assert!(serde_json::from_str::<GameRecordingLine>(line).is_err(), "{line}");
  }

  // The same lines without the field read.
  for line in [
    HEADER,
    r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4"}"#,
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"weapon":"reload"}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"inventory":{"take":{"item":7}}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"control":{"creature":982,"control":{"face":{"yaw":0.0,"pitch":0.0}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"world":{"give":{"owner":982,"section":"medkit"}}}}"#,
  ] {
    assert!(serde_json::from_str::<GameRecordingLine>(line).is_ok(), "{line}");
  }

  let refusal: String = read_refusal("extra", &[HEADER, refused[2]]);

  assert!(refusal.contains("line 2 of the recording"), "{refusal}");
}

/// A header naming no rules is refused at its line, naming the field, as is one naming a difficulty the game has no
/// rule of; the same header naming them reads.
#[test]
fn refuses_a_header_without_rules_at_its_line() {
  for (name, header, why) in [
    (
      "no-rules",
      HEADER.replace(r#""rules":{"difficulty":"stalker"},"#, ""),
      "missing field `rules`",
    ),
    (
      "unknown-difficulty",
      HEADER.replace(r#""stalker""#, r#""legend""#),
      "unknown variant `legend`",
    ),
  ] {
    let refusal: String = read_refusal(name, &[&header, r#"{"kind":"end","tick":10}"#]);

    assert!(refusal.contains("line 1 of the recording"), "{name}: {refusal}");
    assert!(refusal.contains(why), "{name}: {refusal}");
  }

  let file: PathBuf = write_recording("rules", &[HEADER, r#"{"kind":"end","tick":10}"#]);
  let replay: GameReplay = GameReplay::read(&file).expect("the recording reads");

  xrf_fs::remove_file(&file).expect("the recording is removed");

  assert_eq!(replay.get_header().rules.difficulty, Difficulty::Stalker);
}

#[test]
fn reads_the_fields_a_header_names_and_refuses_a_digest_holding_another_count_of_values() {
  let named: &str = concat!(
    r#"{"kind":"header","version":1,"spawn":"all","spawn_guid":"e08f2bd6-0991-7e8a-401f-acbc743ded58","seed":7,"#,
    r#""rules":{"difficulty":"stalker"},"mode":"walk","tick_rate":100,"fields":["tick","level.entered"]}"#
  );
  // Two 32-bit values, 1 and 2, as little-endian bytes in URL-safe Base64.
  let valued: &str = r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4","fields":"AQAAAAIAAAA"}"#;
  let file: PathBuf = write_recording("fields", &[named, valued]);
  let replay: GameReplay = GameReplay::read(&file).expect("the recording reads");

  xrf_fs::remove_file(&file).expect("the recording is removed");

  assert_eq!(replay.get_header().fields, ["tick", "level.entered"]);
  assert_eq!(
    GameRecordedDigest::read(String::from("a95ed3f485ad1aa4"), "AQAAAAIAAAA").expect("the values read"),
    GameRecordedDigest {
      whole: String::from("a95ed3f485ad1aa4"),
      fields: vec![1, 2],
    }
  );
  assert_eq!(
    GameRecordedDigest {
      whole: String::new(),
      fields: vec![1, 2],
    }
    .format_fields(),
    "AQAAAAIAAAA"
  );

  // A digest of one value, or of none, where the header names two; and values not whole words.
  for (name, digest) in [
    (
      "one",
      r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4","fields":"AQAAAA"}"#,
    ),
    ("none", r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4"}"#),
    (
      "ragged",
      r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4","fields":"AQAAAAI"}"#,
    ),
  ] {
    let refusal: String = read_refusal(name, &[named, digest]);

    assert!(
      refusal.contains("holds a digest at tick 100 that does not read"),
      "{name}: {refusal}"
    );
  }
}
