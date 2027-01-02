//! The script section of the game's description.

use serde_json::{Value, json};
use xrf_game_definition::{Definition, DefinitionChoice, DefinitionPart};
use xrf_game_wire::{
  GameFieldDescription, GameFieldShape, GameScriptDescription, GameScriptFunctionDescription,
  GameScriptSideDescription, GameValueDescription,
};
use xrf_math::glam::Vec3;

use crate::description::game_field_describer::GameFieldDescriber;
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
  point: Option<Vec3>,
  /// Some falls.
  falls: Vec<Fall>,
}

#[test]
fn describes_each_parameter_by_the_schema_of_what_it_takes_and_the_meaning_of_its_words() {
  let fields: Vec<GameFieldDescription> = Parameters::describe()
    .fields
    .iter()
    .map(|field| GameFieldDescriber::describe(field, &[]))
    .collect();
  let values: Vec<&GameValueDescription> = fields.iter().filter_map(|field| field.shape.get_value()).collect();
  let schemas: Vec<Value> = values.iter().map(|value| value.schema.clone()).collect();

  assert_eq!(
    schemas,
    [
      json!({ "type": "number", "exclusiveMinimum": 0.0, "maximum": 1.0 }),
      json!({ "type": "integer", "minimum": 0.0 }),
      json!({ "type": "array", "items": { "type": "number", "minimum": -1.0 }, "minItems": 3, "maxItems": 3 }),
      json!({ "type": "string", "enum": ["limp", "held_stiff"] }),
    ]
  );
  assert!(matches!(fields[3].shape, GameFieldShape::List { .. }));
  assert_eq!(
    serde_json::to_value(&values[3].words).expect("written"),
    json!([{ "name": "limp", "about": "Limp." }, { "name": "held_stiff", "about": "Stiff." }])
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
      "subject": { "type": "Creature", "is_optional": false },
      "about": "Launches an online creature off the ground, as a jump or a blast does.",
      "parameters": [{
        "name": "velocity",
        "about": "Change of its velocity.",
        "shape": "value",
        "value": {
          "schema": { "type": "array", "items": { "type": "number", "minimum": -50.0, "maximum": 50.0 }, "minItems": 3, "maxItems": 3 },
          "unit": "metres a second",
          "reference": null,
          "words": [],
        },
        "default": null,
        "required": true,
      }, {
        "name": "space",
        "about": "Axes of the velocity.",
        "shape": "value",
        "value": {
          "schema": { "type": "string", "enum": ["world", "local"] },
          "unit": null,
          "reference": null,
          "words": [
            { "name": "world", "about": "Axes of the world." },
            { "name": "local", "about": "Right of the creature, up and ahead of it, by its facing without the pitch." },
          ],
        },
        "default": "world",
        "required": false,
      }],
      "result": null,
    })
  );
  assert_eq!(
    serde_json::to_value(&find("health").result).expect("written"),
    json!({
      "value": { "schema": { "type": "number" }, "unit": null, "reference": null, "words": [] },
      "is_optional": false,
    })
  );
  assert_eq!(find("is_alive").result, None);
  assert_eq!(find("set_fact").subject, None);
  assert!(
    find("in_state")
      .subject
      .as_ref()
      .is_some_and(|subject| subject.is_optional)
  );
  assert_eq!(
    find("set_fact").parameters[0]
      .shape
      .get_value()
      .and_then(|value| value.reference.as_deref()),
    Some("fact"),
    "the kind of definition it names"
  );
}

#[test]
fn describes_events_and_the_actor_by_the_types_of_their_objects() {
  let description: GameScriptDescription = GameScriptDescriber::describe();
  let GameScriptSideDescription {
    object_types,
    constants,
    functions,
    events,
  } = &description.simulation;

  assert_eq!(
    serde_json::to_value(events.iter().find(|event| event.name == "death").expect("described")).expect("written")["fields"],
    json!([
      { "name": "subject", "type": "entity", "object_type": "Creature", "is_optional": false },
      { "name": "killer", "type": "entity", "object_type": "GameObject", "is_optional": true },
    ])
  );
  assert_eq!(
    events
      .iter()
      .filter(|event| event.has_before_stage)
      .map(|event| event.name.as_str())
      .collect::<Vec<&str>>(),
    ["hit"]
  );
  assert_eq!(constants[0].name, "ACTOR");

  // A reader meets each parent before its own types, and every type that is named.
  let mut known: Vec<&str> = Vec::new();

  for object_type in object_types {
    assert!(
      object_type
        .parent
        .as_deref()
        .is_none_or(|parent| known.contains(&parent))
    );
    known.push(&object_type.name);
  }

  let named = functions
    .iter()
    .filter_map(|function| function.subject.as_ref())
    .map(|subject| &subject.r#type)
    .chain(constants.iter().map(|constant| &constant.r#type))
    .chain(
      events
        .iter()
        .flat_map(|event| &event.fields)
        .filter_map(|field| field.object_type.as_ref()),
    );

  for name in named {
    assert!(known.contains(&name.as_str()), "{name}");
  }
}
