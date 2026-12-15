use serde_json::{Value, json};

use crate::command::command_declaration::CommandDeclaration;
use crate::command::command_kind::CommandKind;
use crate::command::command_real_bounds::CommandRealBounds;
use crate::command::command_real_end::CommandRealEnd;
use crate::command::command_signature::CommandSignature;
use crate::command::values::command_values::CommandValues;
use crate::tests::command::fixtures::{Echo, Pose, Rate, Scale, ScaleArguments};

/// The values `words` read as against `scale`, or the refusal's words.
fn read_scale(words: &str) -> Result<CommandValues, String> {
  CommandValues::read_words(&Scale::signature(), words).map_err(|refusal| refusal.to_string())
}

#[test]
fn derives_an_open_end_beside_a_closed_one_and_a_whole_numbers_as_the_next_one_in() {
  let scale: CommandSignature = Scale::signature();

  assert_eq!(
    scale.arguments[0].kind,
    CommandKind::Real(CommandRealBounds {
      min: CommandRealEnd::Open(0.0),
      max: CommandRealEnd::Open(10.0),
      is_single: true,
    })
  );
  assert_eq!(
    scale.arguments[1].kind,
    CommandKind::Real(CommandRealBounds {
      min: CommandRealEnd::Undeclared,
      max: CommandRealEnd::Undeclared,
      is_single: true,
    })
  );
  assert_eq!(scale.arguments[2].kind, CommandKind::Whole { min: 1, max: 4 });
}

#[test]
fn takes_a_real_inside_its_bounds_and_refuses_one_at_or_past_each_end_open_or_closed() {
  assert!(read_scale("0.5").is_ok());
  assert!(read_scale("9.99").is_ok());

  for (words, refusal) in [
    ("0", "factor is 0, past its bounds above 0 to below 10"),
    ("10", "factor is 10, past its bounds above 0 to below 10"),
    ("-1", "factor is -1, past its bounds above 0 to below 10"),
    ("1 2 0", "steps is 0, past its bounds 1 to 4"),
    ("1 2 5", "steps is 5, past its bounds 1 to 4"),
    (
      "1 2 99999999999999999999",
      "steps is 99999999999999999999, past its bounds 1 to 4",
    ),
    ("1 1e39", "limit is a number an f32 holds, not '1e39'"),
    ("1 inf", "limit is a finite number, not 'inf'"),
  ] {
    assert_eq!(read_scale(words).map(|_| ()), Err(String::from(refusal)), "{words}");
  }

  // A closed end is taken itself.
  assert!(CommandValues::read_words(&Echo::signature(), "1 1 hi").is_ok());
  assert_eq!(
    CommandValues::read_words(&Pose::signature(), "100000 -100000 0").map(|values| values.get("position").cloned()),
    Ok(Some(json!([100_000.0, -100_000.0, 0.0])))
  );
}

#[test]
fn names_only_the_declared_end_of_a_real_its_type_bounds_at_the_other() {
  let rate: CommandSignature = Rate::signature();

  for (words, refusal) in [
    ("0 0 0", "factor is 0, past its bound above 0"),
    ("-1 0 0", "factor is -1, past its bound above 0"),
    ("1 -2 0", "depth is -2, past its bound at least -1"),
    ("1 0 100", "ceiling is 100, past its bound below 100"),
    // A value past what its type holds is refused as no number of it, naming no end the type alone sets.
    ("1e39 0 0", "factor is a number an f32 holds, not '1e39'"),
    ("-1e39 0 0", "factor is -1e39, past its bound above 0"),
  ] {
    assert_eq!(
      CommandValues::read_words(&rate, words)
        .map(|_| ())
        .map_err(|refusal| refusal.to_string()),
      Err(String::from(refusal)),
      "{words}"
    );
  }

  assert!(CommandValues::read_words(&rate, "3.4e38 1e300 -1e300").is_ok());
  // An `f32` past what it holds is named past a declared end on its side.
  assert_eq!(
    CommandValues::read_words(&Pose::signature(), "1e39 0 0")
      .map(|_| ())
      .map_err(|refusal| refusal.to_string()),
    Err(String::from("position is 1e39, past its bounds -100000 to 100000"))
  );
  assert_eq!(
    CommandValues::read_json(&rate, &json!({ "factor": 0.0, "depth": 0, "ceiling": 0 }))
      .map_err(|refusal| refusal.to_string()),
    Err(String::from("factor is 0, past its bound above 0"))
  );

  let schema: Value = rate.create_schema();

  assert_eq!(
    schema["properties"]["factor"],
    json!({ "type": "number", "exclusiveMinimum": 0.0, "description": "Game seconds a second, above 0" })
  );
  assert_eq!(
    schema["properties"]["depth"],
    json!({ "type": "number", "minimum": -1.0, "description": "How deep, at least -1" })
  );
  assert_eq!(
    schema["properties"]["ceiling"],
    json!({ "type": "number", "exclusiveMaximum": 100.0, "description": "How high, below 100" })
  );
  assert_eq!(
    Scale::signature().create_schema()["properties"]["limit"],
    json!({ "type": "number", "description": "The most it scales to" })
  );
}

#[test]
fn names_a_json_number_past_its_type_as_given_and_its_declared_ends_as_its_type_holds_them() {
  let read = |signature: &CommandSignature, given: Value| {
    CommandValues::read_json(signature, &given)
      .map(|_| ())
      .map_err(|refusal| refusal.to_string())
  };

  for (given, refusal) in [
    (
      json!({ "position": [1e39, 0, 0] }),
      "position is 1e39, past its bounds -100000 to 100000",
    ),
    (
      json!({ "position": [0, -2.5e5, 0] }),
      "position is -250000, past its bounds -100000 to 100000",
    ),
  ] {
    assert_eq!(
      read(&Pose::signature(), given.clone()),
      Err(String::from(refusal)),
      "{given}"
    );
  }

  assert_eq!(
    read(&Rate::signature(), json!({ "factor": 1e39, "depth": 0, "ceiling": 0 })),
    Err(String::from("factor is a number an f32 holds, not '1e39'"))
  );
  assert_eq!(
    read(&Rate::signature(), json!({ "factor": -1e39, "depth": 0, "ceiling": 0 })),
    Err(String::from("factor is -1e39, past its bound above 0"))
  );
}

#[test]
fn refuses_json_at_an_open_end_as_its_words_are_refused() {
  for (given, refusal) in [
    (
      json!({ "factor": 0 }),
      "factor is 0, past its bounds above 0 to below 10",
    ),
    (
      json!({ "factor": 10.0 }),
      "factor is 10, past its bounds above 0 to below 10",
    ),
    (json!({ "factor": 1, "steps": 5 }), "steps is 5, past its bounds 1 to 4"),
    (
      json!({ "factor": 1, "steps": 1e30 }),
      "steps is 1e+30, past its bounds 1 to 4",
    ),
  ] {
    assert_eq!(
      CommandValues::read_json(&Scale::signature(), &given)
        .map(|_| ())
        .map_err(|refusal| refusal.to_string()),
      Err(String::from(refusal)),
      "{given}"
    );
  }
}

#[test]
fn writes_an_open_end_as_json_schemas_exclusive_one() {
  let scale: Value = Scale::signature().create_schema();

  assert_eq!(
    scale["properties"]["factor"],
    json!({
      "type": "number",
      "exclusiveMinimum": 0.0,
      "exclusiveMaximum": 10.0,
      "description": "The factor, above 0 and below 10"
    })
  );
  assert_eq!(
    scale["properties"]["steps"],
    json!({ "type": "integer", "minimum": 1, "maximum": 4, "description": "How many steps, above 0 and below 5" })
  );
}

#[test]
fn round_trips_an_f32_at_its_types_own_bounds_through_its_built_line() {
  for limit in [f32::MAX, f32::MIN, 0.1, f32::MIN_POSITIVE] {
    let arguments: ScaleArguments = ScaleArguments {
      factor: 0.1,
      limit: Some(limit),
      steps: None,
    };
    let line: String = Scale::create_line(&arguments).expect("in its bounds");
    let words: &str = line.strip_prefix("scale").expect("names its command");
    let values: CommandValues =
      CommandValues::read_words(&Scale::signature(), words).unwrap_or_else(|refusal| panic!("'{line}': {refusal}"));

    assert_eq!(Scale::read_arguments(&values).expect("read"), arguments, "{line}");
  }

  assert_eq!(
    Scale::create_line(&ScaleArguments {
      factor: 0.1,
      limit: Some(f32::MAX),
      steps: Some(4),
    })
    .expect("in its bounds"),
    "scale 0.1 340282350000000000000000000000000000000 4"
  );
}
