use serde_json::{Value, json};

use crate::command::command_declaration::CommandDeclaration;
use crate::exposed::game_camera_pose_command::GameCameraPoseCommand;
use crate::tests::command::fixtures::{Draw, Echo, Give, Pose};

/// A signature's schema is written as the bridge writes its own tools' by hand (points, `game_wait`'s bounds), so an
/// exposed command's tool reads as they do.
#[test]
fn writes_a_schema_in_the_bridge_s_style() {
  let point = |what: &str| {
    json!({
      "type": "array",
      "items": {
        "type": "number",
        "minimum": -GameCameraPoseCommand::MOST_COORDINATE,
        "maximum": GameCameraPoseCommand::MOST_COORDINATE
      },
      "minItems": 3,
      "maxItems": 3,
      "description": what
    })
  };

  assert_eq!(
    Pose::signature().create_schema(),
    json!({
      "type": "object",
      "properties": {
        "position": point("Where the camera stands"),
        "target": point("The point it looks at"),
        "free": { "type": "boolean", "description": "Stand a free camera there, the actor left standing" },
        "fade": { "type": "boolean", "description": "Cover the view across the jump" }
      },
      "required": ["position"],
      "additionalProperties": false
    })
  );
  assert_eq!(
    Draw::signature().create_schema(),
    json!({
      "type": "object",
      "properties": {
        "kind": {
          "type": "string",
          "enum": ["squads", "smarts", "switch", "graph", "volumes", "ladders"],
          "description": "What to draw"
        },
        "switch": { "type": "boolean", "description": "Whether to draw it; switched with none" }
      },
      "additionalProperties": false
    }),
    "a command requiring nothing lists no required names"
  );
}

#[test]
fn writes_numbers_text_and_lists_with_their_bounds() {
  let echo: Value = Echo::signature().create_schema();
  let give: Value = Give::signature().create_schema();

  assert_eq!(
    echo["properties"]["times"],
    json!({ "type": "integer", "minimum": 1, "maximum": 10, "description": "How many times" })
  );
  assert_eq!(
    echo["properties"]["volume"],
    json!({ "type": "number", "minimum": 0.0, "maximum": 1.0, "description": "How loud" })
  );
  assert_eq!(
    echo["properties"]["line"],
    json!({ "type": "string", "maxLength": 64, "description": "What to say" })
  );
  assert_eq!(echo["required"], json!(["line"]));
  assert_eq!(
    give["properties"]["sections"],
    json!({
      "type": "array",
      "items": { "type": "string", "minLength": 1, "maxLength": 64 },
      "description": "The sections to give"
    })
  );
}
