//! The script section of the game's description.

use serde_json::{Value, json};
use xrf_game_definition::{Definition, DefinitionChoice, DefinitionPart};
use xrf_game_wire::{GameScriptDescription, GameScriptFunctionDescription};

use crate::description::game_script_describer::GameScriptDescriber;

/// Way to fall.
#[derive(DefinitionChoice)]
enum Fall {
  /// Limp.
  Limp,
  /// Stiff.
  HeldStiff,
}

/// Parameters of every written form.
#[derive(Definition)]
#[expect(dead_code, reason = "only its declaration is read")]
struct Parameters {
  /// A share.
  #[field(above = 0, max = 1)]
  share: f32,
  /// A count.
  count: u32,
  /// Some points.
  #[field(min = -1)]
  point: Option<xrf_math::glam::Vec3>,
  /// Some falls.
  falls: Vec<Fall>,
}

#[test]
fn writes_each_parameter_as_the_schema_of_what_it_takes() {
  let schemas: Vec<Value> = Parameters::describe()
    .fields
    .iter()
    .map(GameScriptDescriber::create_field_schema)
    .collect();

  assert_eq!(
    schemas,
    [
      json!({ "type": "number", "exclusiveMinimum": 0.0, "maximum": 1.0 }),
      json!({ "type": "integer", "minimum": 0.0 }),
      json!({ "type": "array", "items": { "type": "number", "minimum": -1.0 }, "minItems": 3, "maxItems": 3 }),
      json!({ "type": "array", "items": { "type": "string", "enum": ["limp", "held_stiff"] } }),
    ]
  );
}

#[test]
fn describes_a_function_by_its_declaration() {
  let description: GameScriptDescription = GameScriptDescriber::describe();
  let find = |name: &str| -> &GameScriptFunctionDescription {
    description
      .simulation
      .functions
      .iter()
      .find(|function| function.name == name)
      .unwrap_or_else(|| panic!("{name} is described"))
  };

  assert_eq!(
    serde_json::to_value(find("launch")).expect("written"),
    json!({
      "name": "launch",
      "kind": "action",
      "subject": "entity",
      "about": "Launches an online creature off the ground, as a jump or a blast does.",
      "parameters": [{
        "name": "velocity",
        "about": "Change of its velocity, in world axes.",
        "schema": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
        "unit": "metres a second",
        "default": null,
        "required": true,
      }],
      "result": null,
    })
  );
  assert_eq!(find("health").result, Some(json!({ "type": "number" })));
  assert_eq!(find("is_alive").result, None);
}
