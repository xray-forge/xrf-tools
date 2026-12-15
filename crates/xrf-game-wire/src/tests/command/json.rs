use serde_json::{Value, json};

use crate::command::command_declaration::CommandDeclaration;
use crate::command::command_signature::CommandSignature;
use crate::command::values::command_values::CommandValues;
use crate::tests::command::fixtures::{Draw, DrawArguments, DrawKind, Echo, Give, Pose, PoseArguments};

/// The values `given` reads as against `signature`, or the refusal's words.
fn read(signature: &CommandSignature, given: &Value) -> Result<Value, String> {
  CommandValues::read_json(signature, given)
    .map(|values| values.to_value())
    .map_err(|refusal| refusal.to_string())
}

#[test]
fn reads_values_as_their_kinds_hold_them_and_into_the_arguments_type() {
  let values: CommandValues = CommandValues::read_json(
    &Pose::signature(),
    &json!({ "position": [1, 2, 3.5], "target": null, "fade": true }),
  )
  .unwrap();

  assert_eq!(
    values.to_value(),
    json!({ "position": [1.0, 2.0, 3.5], "free": false, "fade": true }),
    "a null is left out and a keyword not given is false"
  );
  assert_eq!(
    Pose::read_arguments(&values).unwrap(),
    PoseArguments {
      position: [1.0, 2.0, 3.5],
      target: None,
      free: false,
      fade: true,
    }
  );
  assert_eq!(
    Draw::read_arguments(&CommandValues::read_json(&Draw::signature(), &json!({ "kind": "smarts" })).unwrap()).unwrap(),
    DrawArguments {
      kind: Some(DrawKind::Smarts),
      switch: None,
    }
  );
  assert_eq!(
    read(&Echo::signature(), &json!({ "times": 4.0, "line": "a  b" })),
    Ok(json!({ "times": 4, "line": "a  b" })),
    "a fraction with nothing past its point is a whole number"
  );
  assert_eq!(read(&Give::signature(), &json!({})), Ok(json!({ "sections": [] })));
}

#[test]
fn reads_the_values_a_line_s_words_read() {
  let from_words: CommandValues = CommandValues::read_words(&Pose::signature(), "1 2 3 4 5 6 free").unwrap();
  let from_json: CommandValues = CommandValues::read_json(
    &Pose::signature(),
    &json!({ "position": [1, 2, 3], "target": [4, 5, 6], "free": true }),
  )
  .unwrap();

  assert_eq!(from_words, from_json);
}

#[test]
fn refuses_values_past_bounds_unknown_or_missing_each_in_its_words() {
  assert_eq!(
    read(&Pose::signature(), &json!({ "position": [1e9, 0, 0] })),
    Err(String::from(
      "position is 1000000000, past its bounds -100000 to 100000"
    ))
  );
  assert_eq!(
    read(&Echo::signature(), &json!({ "times": 11, "line": "hi" })),
    Err(String::from("times is 11, past its bounds 1 to 10"))
  );
  assert_eq!(
    read(&Draw::signature(), &json!({ "kind": "rain" })),
    Err(String::from(
      "'rain' is no kind: one of squads, smarts, switch, graph, volumes, ladders"
    ))
  );
  assert_eq!(
    read(&Pose::signature(), &json!({ "fade": true })),
    Err(String::from(
      "pose needs its position: pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]"
    ))
  );
  assert_eq!(
    read(
      &Pose::signature(),
      &json!({ "position": [0, 0, 0], "posiiton": [0, 0, 0] })
    ),
    Err(String::from(
      "pose takes no argument posiiton; it takes position, target, free, fade"
    ))
  );
  assert_eq!(
    read(&Echo::signature(), &json!({ "times": 2.5, "line": "hi" })),
    Err(String::from("times is a whole number, not '2.5'"))
  );
  assert_eq!(
    read(&Pose::signature(), &json!({ "position": [0, 0] })),
    Err(String::from("position is three numbers, x y z, not '[0,0]'"))
  );
  assert_eq!(
    read(&Give::signature(), &json!({ "sections": ["bread", "two words"] })),
    Err(String::from("sections is one word, not 'two words'"))
  );
  assert_eq!(
    read(&Draw::signature(), &json!("squads")),
    Err(String::from("draw's arguments must be an object"))
  );
}
