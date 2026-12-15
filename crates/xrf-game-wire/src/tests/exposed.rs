use serde_json::{Value, json};
use xrf_game_command::{CommandAnswer, CommandDeclaration};

use crate::exposed::game_camera_pose_command::{GameCameraPoseAnswer, GameCameraPoseCommand};
use crate::exposed::game_exposed_command::GameExposedCommand;
use crate::exposed::game_exposed_commands::GameExposedCommands;

#[test]
fn lists_each_exposed_command_once_under_a_tool_of_its_own_found_by_tool_and_by_name() {
  let mut tools: Vec<&str> = Vec::new();
  let mut names: Vec<String> = Vec::new();

  for command in GameExposedCommands::ALL {
    let name: String = command.signature().format_name();

    assert!(command.signature().is_exposed, "{name} is declared exposed");
    assert!(command.tool.starts_with("game_"), "{}", command.tool);
    assert!(!tools.contains(&command.tool), "{} is one command's tool", command.tool);
    assert!(!names.contains(&name), "{name} is offered once");
    assert_eq!(
      GameExposedCommands::find_tool(command.tool).map(|found| found.signature()),
      Some(command.signature())
    );
    assert_eq!(
      GameExposedCommands::find(&name).map(|found| found.tool),
      Some(command.tool)
    );

    tools.push(command.tool);
    names.push(name);
  }

  assert!(
    GameExposedCommands::find_tool("game_console").is_none(),
    "a bridge tool is no command"
  );
  assert!(
    GameExposedCommands::find("camera free").is_none(),
    "a command not exposed is not offered"
  );
  assert_eq!(
    GameExposedCommands::find_tool("game_pose").map(|command| command.signature()),
    Some(GameCameraPoseCommand::signature())
  );
}

#[test]
fn reads_an_exposed_commands_values_against_its_signature_in_the_models_words() {
  let pose: GameExposedCommand = GameExposedCommands::find("camera pose").expect("pose is exposed");
  let read = |values: Value| {
    pose
      .read_values(&values)
      .map(drop)
      .map_err(|refusal| refusal.to_string())
  };

  assert_eq!(read(json!({ "position": [1, 2, 3] })), Ok(()));
  assert_eq!(
    read(json!({ "position": [1, 2, 3], "target": [1, 2, 4], "free": true, "fade": true })),
    Ok(())
  );
  assert_eq!(
    pose
      .read_values(&json!({ "position": [1, 2, 3], "target": null }))
      .map(|values| values.get("target").cloned()),
    Ok(None),
    "a null is a value left out"
  );
  assert_eq!(
    GameExposedCommands::require("camera free").err().as_deref(),
    Some("'camera free' is no command the bridge offers as a tool")
  );

  for (values, refusal) in [
    (
      json!({ "position": [100_001, 0, 0] }),
      "position is 100001, past its bounds -100000 to 100000",
    ),
    (
      json!({ "position": [1e39, 0, 0] }),
      "position is 1e39, past its bounds -100000 to 100000",
    ),
    (
      json!({ "position": [1, 2] }),
      "position is three numbers, x y z, not '[1,2]'",
    ),
    (
      json!({ "target": [1, 2, 3] }),
      "camera pose needs its position: camera pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]",
    ),
    (
      json!({ "position": [1, 2, 3], "camera": "free" }),
      "camera pose takes no argument camera; it takes position, target, free, fade",
    ),
    (json!([1, 2, 3]), "camera pose's arguments must be an object"),
  ] {
    assert_eq!(read(values.clone()).err().as_deref(), Some(refusal), "{values}");
  }
}

#[test]
fn writes_a_commands_answer_schema_from_the_type_it_answers_every_field_written_null_where_left_empty() {
  let schema: Value = GameCameraPoseAnswer::create_schema();
  let point = |description: &str, kind: Value| {
    json!({
      "type": kind,
      "items": { "type": "number" },
      "minItems": 3,
      "maxItems": 3,
      "description": description
    })
  };

  assert_eq!(
    GameExposedCommands::find_tool("game_pose").and_then(|command| command.create_answer_schema()),
    Some(schema.clone())
  );
  assert_eq!(
    schema["required"],
    json!(["position", "target", "free", "taken", "view"])
  );
  assert_eq!(schema["additionalProperties"], json!(false));
  assert_eq!(
    schema["properties"]["position"],
    point(
      "Where the camera stands, x y z in metres in engine space",
      json!("array")
    )
  );
  assert_eq!(
    schema["properties"]["target"],
    point(
      "The point it looks at, x y z in metres in engine space; null where it faces as the view faced",
      json!(["array", "null"])
    )
  );
  assert_eq!(schema["properties"]["free"]["type"], json!("boolean"));
  assert_eq!(schema["properties"]["taken"]["type"], json!(["integer", "null"]));
  assert_eq!(schema["properties"]["taken"]["minimum"], json!(0));
  assert_eq!(schema["properties"]["view"]["type"], json!("string"));

  // What it writes is what its schema names.
  let written: Value = serde_json::to_value(GameCameraPoseAnswer {
    position: [1.0, 2.0, 3.0],
    target: None,
    free: false,
    taken: Some(42),
    view: String::from("actor"),
  })
  .expect("written");
  let mut names: Vec<&String> = written.as_object().expect("an object").keys().collect();
  let mut declared: Vec<&String> = schema["properties"].as_object().expect("properties").keys().collect();

  names.sort();
  declared.sort();
  assert_eq!(names, declared);
  assert_eq!(written["target"], Value::Null);
}
