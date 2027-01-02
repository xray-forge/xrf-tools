use serde_json::{Value, json};
use xrf_collections::BTreeMap;

use crate::description::console::game_console_command_description::GameConsoleCommandDescription;
use crate::description::console::game_console_description::GameConsoleDescription;
use crate::description::definition::game_definition_kind_description::GameDefinitionKindDescription;
use crate::description::definition::game_definition_part_description::GameDefinitionPartDescription;
use crate::description::definition::game_definition_variant_description::GameDefinitionVariantDescription;
use crate::description::definition::game_definition_variants_description::GameDefinitionVariantsDescription;
use crate::description::definition::game_part_container::GamePartContainer;
use crate::description::field::game_field_description::GameFieldDescription;
use crate::description::field::game_field_shape::GameFieldShape;
use crate::description::field::game_value_description::GameValueDescription;
use crate::description::field::game_word_description::GameWordDescription;
use crate::description::game_availability::GameAvailability;
use crate::description::game_description::GameDescription;
use crate::description::game_description_digest::GameDescriptionDigest;
use crate::description::game_environment_variable_description::GameEnvironmentVariableDescription;
use crate::description::game_read_description::GameReadDescription;
use crate::description::launch::game_launch_description::GameLaunchDescription;
use crate::description::launch::game_launch_option_description::GameLaunchOptionDescription;
use crate::description::launch::game_launch_verb_description::GameLaunchVerbDescription;
use crate::description::script::game_script_constant_description::GameScriptConstantDescription;
use crate::description::script::game_script_description::GameScriptDescription;
use crate::description::script::game_script_event_description::GameScriptEventDescription;
use crate::description::script::game_script_event_field_description::GameScriptEventFieldDescription;
use crate::description::script::game_script_function_description::GameScriptFunctionDescription;
use crate::description::script::game_script_function_kind::GameScriptFunctionKind;
use crate::description::script::game_script_object_type_description::GameScriptObjectTypeDescription;
use crate::description::script::game_script_side_description::GameScriptSideDescription;
use crate::description::script::game_script_subject_description::GameScriptSubjectDescription;
use crate::description::setting::game_setting_description::GameSettingDescription;
use crate::description::setting::game_settings_description::GameSettingsDescription;

fn describe() -> GameDescription {
  GameDescription {
    launch: GameLaunchDescription {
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
          name: String::from("seed"),
          help: String::from("Simulation seed"),
          value_name: Some(String::from("SEED")),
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
    console: GameConsoleDescription {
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
    settings: GameSettingsDescription {
      presets: vec![String::from("low"), String::from("high")],
      default_preset: String::from("high"),
      settings: vec![GameSettingDescription {
        name: String::from("view.distance"),
        about: String::from("Distance drawn, in metres"),
        schema: json!({ "type": "number", "minimum": 1.0 }),
        words: Vec::new(),
        unset: None,
        defaults: BTreeMap::from([
          (String::from("low"), String::from("100")),
          (String::from("high"), String::from("300")),
        ]),
      }],
    },
    environment: vec![GameEnvironmentVariableDescription {
      name: String::from("RUST_LOG"),
      about: String::from("Log filter"),
      takes: String::from("text"),
      default: String::from("`info`"),
    }],
    reads: vec![GameReadDescription {
      name: String::from("alife"),
      about: String::from("A-Life's state"),
      input: json!({
        "type": "object",
        "properties": { "rows": { "type": "integer" } },
        "additionalProperties": false
      }),
    }],
    script: GameScriptDescription {
      api_version: String::from("0.1.0"),
      simulation: GameScriptSideDescription {
        object_types: vec![GameScriptObjectTypeDescription {
          name: String::from("Creature"),
          about: String::from("A creature"),
          parent: Some(String::from("GameObject")),
        }],
        constants: vec![GameScriptConstantDescription {
          name: String::from("ACTOR"),
          about: String::from("The player's creature"),
          r#type: String::from("Creature"),
        }],
        functions: vec![GameScriptFunctionDescription {
          name: String::from("set_health"),
          kind: GameScriptFunctionKind::Action,
          subject: Some(GameScriptSubjectDescription {
            r#type: String::from("Creature"),
            is_optional: false,
          }),
          about: String::from("Sets the health"),
          parameters: vec![GameFieldDescription {
            name: String::from("health"),
            about: String::from("New health"),
            shape: GameFieldShape::Value {
              value: GameValueDescription {
                schema: json!({ "type": "number" }),
                unit: None,
                reference: None,
                words: Vec::new(),
              },
            },
            default: None,
            is_required: true,
          }],
          result: None,
        }],
        events: vec![GameScriptEventDescription {
          name: String::from("death"),
          about: String::from("A creature died"),
          has_before_stage: false,
          fields: vec![
            GameScriptEventFieldDescription {
              name: String::from("subject"),
              r#type: String::from("entity"),
              object_type: Some(String::from("Creature")),
              is_optional: false,
            },
            GameScriptEventFieldDescription {
              name: String::from("killer"),
              r#type: String::from("entity"),
              object_type: Some(String::from("Creature")),
              is_optional: true,
            },
          ],
        }],
      },
    },
    definitions: vec![GameDefinitionKindDescription {
      name: String::from("weapon"),
      parts: vec![
        GameDefinitionPartDescription {
          paths: vec![String::new()],
          container: GamePartContainer::Single,
          about: String::from("A firearm"),
          fields: vec![GameFieldDescription {
            name: String::from("fire"),
            about: String::from("How it fires"),
            shape: GameFieldShape::Part {
              part: String::from("fire"),
              is_optional: false,
            },
            default: None,
            is_required: false,
          }],
          variants: None,
        },
        GameDefinitionPartDescription {
          paths: vec![String::from("fire")],
          container: GamePartContainer::Single,
          about: String::from("Fire of a firearm"),
          fields: vec![GameFieldDescription {
            name: String::from("modes"),
            about: String::from("Its modes"),
            shape: GameFieldShape::List {
              value: GameValueDescription {
                schema: json!({ "type": "string", "enum": ["single"] }),
                unit: None,
                reference: None,
                words: vec![GameWordDescription {
                  name: String::from("single"),
                  about: String::from("One round"),
                }],
              },
            },
            default: Some(String::from("single")),
            is_required: false,
          }],
          variants: Some(GameDefinitionVariantsDescription {
            field: String::from("modes"),
            variants: vec![GameDefinitionVariantDescription {
              name: String::from("single"),
              call: None,
              fields: Vec::new(),
            }],
          }),
        },
      ],
    }],
    ..GameDescription::default()
  }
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
  assert_eq!(
    written["environment"][0],
    json!({
      "name": "RUST_LOG",
      "about": "Log filter",
      "takes": "text",
      "default": "`info`",
    })
  );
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
        "object_types": [{ "name": "Creature", "about": "A creature", "parent": "GameObject" }],
        "constants": [{ "name": "ACTOR", "about": "The player's creature", "type": "Creature" }],
        "functions": [{
          "name": "set_health",
          "kind": "action",
          "subject": { "type": "Creature", "is_optional": false },
          "about": "Sets the health",
          "parameters": [{
            "name": "health",
            "about": "New health",
            "shape": "value",
            "value": { "schema": { "type": "number" }, "unit": null, "reference": null, "words": [] },
            "default": null,
            "required": true,
          }],
          "result": null,
        }],
        "events": [{
          "name": "death",
          "about": "A creature died",
          "has_before_stage": false,
          "fields": [
            { "name": "subject", "type": "entity", "object_type": "Creature", "is_optional": false },
            { "name": "killer", "type": "entity", "object_type": "Creature", "is_optional": true },
          ],
        }],
      },
    })
  );
  assert_eq!(
    written["settings"],
    json!({
      "presets": ["low", "high"],
      "default_preset": "high",
      "settings": [{
        "name": "view.distance",
        "about": "Distance drawn, in metres",
        "schema": { "type": "number", "minimum": 1.0 },
        "words": [],
        "unset": null,
        "defaults": { "low": "100", "high": "300" },
      }],
    })
  );
  assert_eq!(
    written["definitions"][0]["parts"][0]["fields"][0],
    json!({
      "name": "fire",
      "about": "How it fires",
      "shape": "part",
      "part": "fire",
      "optional": false,
      "default": null,
      "required": false,
    })
  );
  assert_eq!(
    written["definitions"][0]["parts"][1],
    json!({
      "paths": ["fire"],
      "container": "single",
      "about": "Fire of a firearm",
      "fields": [{
        "name": "modes",
        "about": "Its modes",
        "shape": "list",
        "value": {
          "schema": { "type": "string", "enum": ["single"] },
          "unit": null,
          "reference": null,
          "words": [{ "name": "single", "about": "One round" }],
        },
        "default": "single",
        "required": false,
      }],
      "variants": {
        "field": "modes",
        "variants": [{ "name": "single", "call": null, "fields": [] }],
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
    "3fed3c48495b94bf",
    "pinned: a change of the hash or of the canonical form moves every bridge's digest"
  );
}
