use serde_json::{Value, json};

use crate::description::game_console_command_description::GameConsoleCommandDescription;
use crate::description::game_console_description::GameConsoleDescription;
use crate::description::game_description::GameDescription;
use crate::description::game_description_digest::GameDescriptionDigest;
use crate::description::game_launch_description::GameLaunchDescription;
use crate::description::game_launch_option_description::GameLaunchOptionDescription;

/// A description of one option and one command.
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
      }],
    },
    GameConsoleDescription {
      commands: vec![GameConsoleCommandDescription {
        name: String::from("step"),
        about: String::from("runs the game a number of ticks"),
        availability: String::from("development"),
        usage: String::from("[ticks]"),
        input: json!({ "type": "object", "properties": { "ticks": { "type": "integer" } }, "additionalProperties": false }),
        exposure: None,
        answer: None,
      }],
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
    })
  );
  assert_eq!(written["console"]["commands"][0]["exposure"], Value::Null);
  assert_eq!(
    serde_json::from_value::<GameDescription>(written).expect("a description reads"),
    describe(),
    "read back as written"
  );
}

#[test]
fn digests_the_canonical_json_to_one_stable_number_a_change_moves() {
  let digest: GameDescriptionDigest = GameDescriptionDigest::of(&describe());
  let mut changed: GameDescription = describe();

  changed.console.commands[0].exposure = Some(String::from("game_step"));

  assert_eq!(digest, GameDescriptionDigest::of(&describe()));
  assert_ne!(digest, GameDescriptionDigest::of(&changed));
  assert_eq!(
    digest.to_string(),
    "04eef5df12975628",
    "pinned: a change of the hash or of the canonical form moves every bridge's digest"
  );
}
