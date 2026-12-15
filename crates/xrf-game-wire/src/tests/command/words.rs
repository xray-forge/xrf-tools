use serde_json::{Value, json};

use crate::command::command_declaration::CommandDeclaration;
use crate::command::command_signature::CommandSignature;
use crate::command::values::command_values::CommandValues;
use crate::tests::command::fixtures::{Draw, Echo, Give, Pose, PoseArguments, WeatherSet};

/// The values `line`, a whole console line, reads as against `signature`, its command's name taken off.
fn read(signature: &CommandSignature, line: &str) -> Result<CommandValues, String> {
  let words: &str = line
    .strip_prefix(signature.format_name().as_str())
    .expect("the line names its command");

  CommandValues::read_words(signature, words).map_err(|refusal| refusal.to_string())
}

#[test]
fn writes_the_words_it_reads_back_as_the_same_line() {
  let lines: [(CommandSignature, &str); 12] = [
    (Pose::signature(), "pose 1 2 3"),
    (Pose::signature(), "pose 1.5 -2 3 4 5 6 free fade"),
    (Pose::signature(), "pose 0.1 0 0 fade"),
    (Draw::signature(), "draw"),
    (Draw::signature(), "draw on"),
    (Draw::signature(), "draw switch off"),
    (WeatherSet::signature(), "weather set rain cut"),
    (Echo::signature(), "echo hello"),
    (Echo::signature(), "echo 3 0.5 hello   there"),
    (Echo::signature(), "echo 0.25 3 apples"),
    (Give::signature(), "give"),
    (Give::signature(), "give bread vodka medkit"),
  ];

  for (signature, line) in lines {
    let values: CommandValues = read(&signature, line).unwrap_or_else(|refusal| panic!("'{line}': {refusal}"));

    assert_eq!(values.create_line(&signature), line);
  }
}

#[test]
fn passes_over_an_optional_argument_a_later_one_takes_the_word_for() {
  let draw: CommandValues = read(&Draw::signature(), "draw ON").unwrap();
  let echo: CommandValues = read(&Echo::signature(), "echo 0.25 3 apples").unwrap();

  assert_eq!(draw.get("kind"), None);
  assert_eq!(draw.get("switch"), Some(&Value::Bool(true)), "a switch in any case");
  assert_eq!(
    echo.to_value(),
    json!({ "volume": 0.25, "line": "3 apples" }),
    "a fraction is no count, and the rest of the line keeps its words"
  );
}

#[test]
fn round_trips_a_typed_value_through_its_built_line() {
  let arguments: PoseArguments = PoseArguments {
    position: [1.0, 2.5, -3.0],
    target: None,
    free: true,
    fade: false,
  };
  let line: String = Pose::create_line(&arguments).unwrap();
  let values: CommandValues = read(&Pose::signature(), &line).unwrap();

  assert_eq!(line, "pose 1 2.5 -3 free");
  assert_eq!(Pose::read_arguments(&values).unwrap(), arguments);
}

#[test]
fn refuses_words_no_argument_takes_naming_the_first_that_could() {
  assert_eq!(
    read(&Pose::signature(), "pose 1 2"),
    Err(String::from("position is three numbers, x y z, not '1 2'"))
  );
  assert_eq!(
    read(&Pose::signature(), "pose 1 2 x"),
    Err(String::from("position is a number, not 'x'"))
  );
  assert_eq!(
    read(&Draw::signature(), "draw rain"),
    Err(String::from(
      "'rain' is no kind: one of squads, smarts, switch, graph, volumes, ladders"
    ))
  );
  assert_eq!(
    read(&Draw::signature(), "draw squads maybe"),
    Err(String::from("'maybe' is neither on nor off"))
  );
  assert_eq!(
    read(&Draw::signature(), "draw squads on off"),
    Err(String::from("'off' is past what draw takes"))
  );
  assert_eq!(
    read(&WeatherSet::signature(), "weather set"),
    Err(String::from("weather set needs its cycle: weather set <cycle> [cut]"))
  );
  assert_eq!(
    read(&WeatherSet::signature(), "weather set rain now"),
    Err(String::from("'now' is past what weather set takes"))
  );
  assert_eq!(
    read(&Pose::signature(), "pose 1 2 300000"),
    Err(String::from("position is 300000, past its bounds -100000 to 100000"))
  );
}
