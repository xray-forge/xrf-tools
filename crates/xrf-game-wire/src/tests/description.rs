use serde_json::{Value, json};

use crate::description::game_availability::GameAvailability;
use crate::description::game_console_command_description::GameConsoleCommandDescription;
use crate::description::game_console_description::GameConsoleDescription;
use crate::description::game_description::GameDescription;
use crate::description::game_description_digest::GameDescriptionDigest;
use crate::description::game_launch_description::GameLaunchDescription;
use crate::description::game_launch_option_description::GameLaunchOptionDescription;
use crate::description::game_launch_verb_description::GameLaunchVerbDescription;
use crate::description::game_read_description::GameReadDescription;
use crate::description::game_script_description::GameScriptDescription;
use crate::description::game_script_function_description::GameScriptFunctionDescription;
use crate::description::game_script_function_kind::GameScriptFunctionKind;
use crate::description::game_script_parameter_description::GameScriptParameterDescription;
use crate::description::game_script_side_description::GameScriptSideDescription;
use crate::description::game_script_subject::GameScriptSubject;

fn describe() -> GameDescription {
  GameDescription::new(
    GameLaunchDescription {
      options: vec![GameLaunchOptionDescription {
        name: String::from("window-input"),
        help: String::from("Whether window input plays"),
        value_name: Some(String::from("ON|OFF")),
        possible_values: vec![String::from("on"), String::from("off")],
        default: None,
        is_flag: false,
        is_required: false,
        availability: GameAvailability::Release,
      }],
      verbs: vec![GameLaunchVerbDescription {
        name: String::from("start"),
        about: String::from("Starts a new game"),
        arguments: vec![GameLaunchOptionDescription {
          name: String::from("spawn"),
          help: String::from("Spawn to start from"),
          value_name: Some(String::from("SPAWN")),
          possible_values: Vec::new(),
          default: None,
          is_flag: false,
          is_required: true,
          availability: GameAvailability::Release,
        }],
        options: vec![GameLaunchOptionDescription {
          name: String::from("paused"),
          help: String::from("Starts the game paused"),
          value_name: None,
          possible_values: Vec::new(),
          default: None,
          is_flag: true,
          is_required: false,
          availability: GameAvailability::Development,
        }],
      }],
    },
    GameConsoleDescription {
      commands: vec![GameConsoleCommandDescription {
        name: String::from("step"),
        about: String::from("runs the game a number of ticks"),
        availability: GameAvailability::Development,
        usage: String::from("[ticks]"),
        input: json!({ "type": "object", "properties": { "ticks": { "type": "integer" } }, "additionalProperties": false }),
        exposure: None,
        answer: None,
      }],
    },
    vec![GameReadDescription {
      name: String::from("alife"),
      about: String::from("A-Life's state"),
      input: json!({
        "type": "object",
        "properties": { "rows": { "type": "integer" } },
        "additionalProperties": false
      }),
    }],
    GameScriptDescription {
      api_version: String::from("0.1.0"),
      simulation: GameScriptSideDescription {
        functions: vec![GameScriptFunctionDescription {
          name: String::from("set_health"),
          kind: GameScriptFunctionKind::Action,
          subject: GameScriptSubject::Entity,
          about: String::from("Sets the health"),
          parameters: vec![GameScriptParameterDescription {
            name: String::from("health"),
            about: String::from("New health"),
            schema: json!({ "type": "number" }),
            unit: None,
            default: None,
            is_required: true,
          }],
          result: None,
        }],
      },
    },
  )
}

#[test]
fn writes_each_section_as_plain_json_in_its_format_version() {
  let written: Value = serde_json::to_value(describe()).expect("a description writes");

  assert_eq!(written["format_version"], json!(GameDescription::FORMAT_VERSION));
  assert_eq!(
    written["launch"]["options"][0],
    json!({
      "name": "window-input",
      "help": "Whether window input plays",
      "value_name": "ON|OFF",
      "possible_values": ["on", "off"],
      "default": null,
      "flag": false,
      "required": false,
      "availability": "release",
    })
  );
  assert_eq!(written["launch"]["verbs"][0]["name"], json!("start"));
  assert_eq!(
    written["launch"]["verbs"][0]["options"][0]["availability"],
    json!("development")
  );
  assert_eq!(written["launch"]["verbs"][0]["arguments"][0]["required"], json!(true));
  assert_eq!(written["console"]["commands"][0]["exposure"], Value::Null);
  assert_eq!(written["console"]["commands"][0]["availability"], json!("development"));
  assert_eq!(
    written["reads"][0],
    json!({
      "name": "alife",
      "about": "A-Life's state",
      "input": { "type": "object", "properties": { "rows": { "type": "integer" } }, "additionalProperties": false },
    })
  );
  assert_eq!(
    written["script"],
    json!({
      "api_version": "0.1.0",
      "simulation": {
        "functions": [{
          "name": "set_health",
          "kind": "action",
          "subject": "entity",
          "about": "Sets the health",
          "parameters": [{
            "name": "health",
            "about": "New health",
            "schema": { "type": "number" },
            "unit": null,
            "default": null,
            "required": true,
          }],
          "result": null,
        }],
      },
    })
  );
  assert_eq!(
    serde_json::from_value::<GameDescription>(written).expect("a description reads"),
    describe(),
    "read back as written"
  );
}

#[test]
fn reads_an_availability_only_as_one_of_its_two_levels() {
  assert_eq!(
    [json!("release"), json!("development")]
      .map(|written| serde_json::from_value::<GameAvailability>(written).expect("a level reads")),
    [GameAvailability::Release, GameAvailability::Development]
  );
  assert!(
    serde_json::from_value::<GameAvailability>(json!("cheat")).is_err(),
    "no third level"
  );
}

#[test]
fn digests_the_canonical_json_to_one_stable_number_a_change_moves() {
  let digest: GameDescriptionDigest = GameDescriptionDigest::of(&describe());
  let mut changed: GameDescription = describe();

  changed.console.commands[0].exposure = Some(String::from("step"));

  assert_eq!(digest, GameDescriptionDigest::of(&describe()));
  assert_ne!(digest, GameDescriptionDigest::of(&changed));
  assert_eq!(
    digest.to_string(),
    "1b0da323ecdef771",
    "pinned: a change of the hash or of the canonical form moves every bridge's digest"
  );
}
