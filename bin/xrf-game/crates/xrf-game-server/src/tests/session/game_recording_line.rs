//! Lines of a recording: every command form reads back as written, and invalid lines are refused by number.

use std::path::PathBuf;
use std::time::Duration;

use xrf_game_contract::{MovementAction, MovementHeading, MovementInputKind, MovementLean, WeaponCommand};
use xrf_game_inventory::InventoryCommand;
use xrf_game_movement::{MovementCamera, MovementInput};
use xrf_game_navigation::{PatrolCommand, PatrolRouteType};
use xrf_game_objects::EntityName;
use xrf_game_state::fixtures::difficulty_fixtures::choose_presets;
use xrf_game_state::fixtures::fixture_states::{control_command, world_command};
use xrf_game_state::{
  DifficultyCommand, GameAttackCommand, GameAttributeCommand, GameControl, GameControlCommand, GameEffectCommand,
  GameExplodeCommand, GameHitCommand, GameKnockdownCommand, GameLaunchCommand, GameSpawnCommand, GameThrowCommand,
  GameTimeCommand, GameWorldCommand,
};
use xrf_math::glam::Vec3;
use xrf_testing::GeneratedResources;

use crate::session::record::game_recorded_digest::GameRecordedDigest;
use crate::session::record::game_recorded_level::{GameRecordedCommand, GameRecordedLevel};
use crate::session::record::game_recording_line::GameRecordingLine;
use crate::session::record::game_replay::GameReplay;

const HEADER: &str = concat!(
  r#"{"kind":"header","version":1,"world":"0123456789abcdef","seed":7,"#,
  r#""rules":{"difficulties":{"gameplay":{"preset":"stalker"}}},"mode":"walk","tick_rate":100}"#
);

fn line(command: GameRecordedCommand) -> GameRecordingLine {
  GameRecordingLine::Command { tick: 5, command }
}

fn control(control: GameControl) -> GameRecordedCommand {
  control_command(GameControlCommand { creature: 982, control })
}

fn forms() -> Vec<GameRecordedCommand> {
  let inventory: Vec<InventoryCommand> = vec![
    InventoryCommand::Take { item: 7 },
    InventoryCommand::TakeAll { holder: 8 },
    InventoryCommand::Put { holder: 8, item: 7 },
    InventoryCommand::Move {
      item: 7,
      slot: Some(String::from("primary")),
    },
    InventoryCommand::Move { item: 7, slot: None },
    InventoryCommand::Drop { item: 7 },
    InventoryCommand::DropActive,
    InventoryCommand::Activate {
      slots: vec![String::from("primary")],
    },
    InventoryCommand::Activate { slots: Vec::new() },
    InventoryCommand::Use { item: 7 },
    InventoryCommand::SetQuick {
      slot: 1,
      entity: Some(EntityName::new("medkit")),
    },
    InventoryCommand::SetQuick { slot: 1, entity: None },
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
      entity: EntityName::new("stalker"),
    }),
    GameWorldCommand::Attack(GameAttackCommand {
      attacker: 7311,
      target: Some(7327),
    }),
    GameWorldCommand::Attack(GameAttackCommand {
      attacker: 7311,
      target: None,
    }),
    GameWorldCommand::Hit(GameHitCommand {
      creature: 7311,
      damage_type: String::from("burn"),
      power: 0.5,
      armor_piercing: 0.25,
      bone: Some(String::from("bip01_head")),
      attacker: Some(7327),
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
    GameWorldCommand::Throw(GameThrowCommand {
      entity: EntityName::new("grenade_f1"),
      speed: 12.5,
    }),
    GameWorldCommand::Explode(GameExplodeCommand {
      entity: EntityName::new("grenade_f1"),
      position: Vec3::new(1.0, 2.0, 3.0),
    }),
    GameWorldCommand::Give {
      owner: 982,
      entity: EntityName::new("medkit"),
    },
    GameWorldCommand::ChangeEffects(GameEffectCommand::Apply {
      creature: 7311,
      effect: String::from("medkit_health"),
    }),
    GameWorldCommand::ChangeEffects(GameEffectCommand::Remove {
      creature: 7311,
      effect: String::from("medkit_health"),
    }),
    GameWorldCommand::ChangeEffects(GameEffectCommand::RemoveAll { creature: 7311 }),
    GameWorldCommand::SetAttribute(GameAttributeCommand {
      creature: 7311,
      attribute: String::from("satiety"),
      value: 0.25,
    }),
    GameWorldCommand::ChangeDifficulty(DifficultyCommand::SetPreset {
      difficulty: String::from("gameplay"),
      preset: String::from("veteran"),
    }),
    GameWorldCommand::ChangeDifficulty(DifficultyCommand::SetValue {
      difficulty: String::from("my_mod.survival"),
      path: String::from("damage_dealt"),
      value: String::from("0.9"),
    }),
  ];

  inventory
    .into_iter()
    .map(GameControl::Inventory)
    .chain(controls)
    .map(control)
    .chain(world.into_iter().map(world_command))
    .collect()
}

fn write_recording(name: &str, lines: &[&str]) -> PathBuf {
  GeneratedResources::write(&format!("game/lines/{name}.jsonl"), lines.join("\n")).expect("the recording is written")
}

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

  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Inventory(InventoryCommand::Take {
      item: 7
    }))))
    .expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"inventory":{"take":{"item":7}}}}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Inventory(InventoryCommand::TakeAll {
      holder: 8
    }))))
    .expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"inventory":{"take_all":{"holder":8}}}}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Inventory(InventoryCommand::Drop {
      item: 7
    }))))
    .expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"inventory":{"drop":{"item":7}}}}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Inventory(InventoryCommand::DropActive)))).expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"inventory":"drop_active"}}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(control(GameControl::Use))).expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":"use"}}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(world_command(GameWorldCommand::Noclip))).expect("a line"),
    r#"{"kind":"command","tick":5,"command":{"source":"console","kind":{"world":"noclip"}}}"#
  );
  assert_eq!(
    serde_json::to_string(&line(world_command(GameWorldCommand::ChangeDifficulty(
      DifficultyCommand::SetPreset {
        difficulty: String::from("gameplay"),
        preset: String::from("veteran"),
      }
    ))))
    .expect("a line"),
    concat!(
      r#"{"kind":"command","tick":5,"command":{"source":"console","kind":{"world":{"change_difficulty":"#,
      r#"{"set_preset":{"difficulty":"gameplay","preset":"veteran"}}}}}}"#
    )
  );

  let file: PathBuf = write_recording("forms", &[HEADER, r#"{"kind":"end","tick":10}"#]);

  assert!(GameReplay::read(&file).is_ok(), "the header and end read");
  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn refuses_a_line_of_the_old_command_form_at_its_line_number() {
  for old in [
    r#"{"kind":"command","tick":220,"command":{"inventory":{"give":{"owner":982,"entity":"medkit"}}}}"#,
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
      r#"{"kind":"header","version":1,"world":"0123456789abcdef","seed":7,"#,
      r#""rules":{"difficulties":{"gameplay":{"preset":"stalker"}}},"mode":"walk","tick_rate":100,"build":"x"}"#
    ),
    r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4","note":1}"#,
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"weapon":"reload"},"by":"key"}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"inventory":{"take":{"owner":982,"item":7}}}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"face":{"yaw":0.0,"pitch":0.0,"roll":0.0}}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"source":"console","kind":{"world":{"give":{"owner":982,"entity":"medkit","count":2}}}}}"#,
  ];

  for line in refused {
    assert!(serde_json::from_str::<GameRecordingLine>(line).is_err(), "{line}");
  }

  // The same lines without the unknown field are valid.
  for line in [
    HEADER,
    r#"{"kind":"digest","tick":100,"digest":"a95ed3f485ad1aa4"}"#,
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"weapon":"reload"}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"inventory":{"take":{"item":7}}}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"source":"player","kind":{"control":{"creature":982,"control":{"face":{"yaw":0.0,"pitch":0.0}}}}}}"#,
    r#"{"kind":"command","tick":5,"command":{"source":"console","kind":{"world":{"give":{"owner":982,"entity":"medkit"}}}}}"#,
  ] {
    assert!(serde_json::from_str::<GameRecordingLine>(line).is_ok(), "{line}");
  }

  let refusal: String = read_refusal("extra", &[HEADER, refused[2]]);

  assert!(refusal.contains("line 2 of the recording"), "{refusal}");
}

#[test]
fn refuses_a_header_without_rules_at_its_line() {
  for (name, header, why) in [
    (
      "no-rules",
      HEADER.replace(r#""rules":{"difficulties":{"gameplay":{"preset":"stalker"}}},"#, ""),
      "missing field `rules`",
    ),
    (
      "no-preset",
      HEADER.replace(r#""preset":"stalker""#, ""),
      "missing field `preset`",
    ),
  ] {
    let refusal: String = read_refusal(name, &[&header, r#"{"kind":"end","tick":10}"#]);

    assert!(refusal.contains("line 1 of the recording"), "{name}: {refusal}");
    assert!(refusal.contains(why), "{name}: {refusal}");
  }

  let file: PathBuf = write_recording("rules", &[HEADER, r#"{"kind":"end","tick":10}"#]);
  let replay: GameReplay = GameReplay::read(&file).expect("the recording reads");

  xrf_fs::remove_file(&file).expect("the recording is removed");

  assert_eq!(replay.get_header().rules, choose_presets(&[("gameplay", "stalker")]));
}

#[test]
fn reads_the_fields_a_header_names_and_refuses_a_digest_holding_another_count_of_values() {
  let named: &str = concat!(
    r#"{"kind":"header","version":1,"world":"0123456789abcdef","seed":7,"#,
    r#""rules":{"difficulties":{"gameplay":{"preset":"stalker"}}},"mode":"walk","tick_rate":100,"fields":["tick","level.entered"]}"#
  );
  // The values 1 and 2 as little-endian 32-bit words in URL-safe Base64.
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

  // The header names two fields; these digests hold one value, none, or a partial word.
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
