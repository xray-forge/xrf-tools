use serde_json::{Value, json};

use crate::command_declaration::CommandDeclaration;
use crate::command_signature::CommandSignature;
use crate::tests::fixtures::{Draw, Echo, Give, Hire, Pick, Pose, PoseArguments, WeatherSet};
use crate::values::command_values::CommandValues;

fn read(signature: &CommandSignature, line: &str) -> Result<CommandValues, String> {
  let words: &str = line
    .strip_prefix(signature.format_name().as_str())
    .expect("the line names its command");

  CommandValues::read_words(signature, words).map_err(|error| error.to_string())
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
    let values: CommandValues = read(&signature, line).unwrap_or_else(|error| panic!("'{line}': {error}"));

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
fn refuses_a_number_past_its_bounds_though_a_later_argument_takes_the_word() {
  let error: String = read(&Echo::signature(), "echo 11 apples").unwrap_err();

  assert_eq!(error, "times is 11, past its bounds 1 to 10");
}

#[test]
fn writes_a_number_by_its_name_where_one_left_out_before_it_would_refuse_it() {
  let values: CommandValues = read(&Pick::signature(), "pick creature=987654").unwrap();
  let line: String = values.create_line(&Pick::signature());

  assert_eq!(line, "pick creature=987654");
  assert_eq!(read(&Pick::signature(), &line), Ok(values.clone()));
  assert_eq!(
    read(&Pick::signature(), "pick 987654"),
    Ok(values),
    "another number takes what is past the bounds of the first"
  );
}

#[test]
fn reads_an_argument_by_its_name_wherever_it_stands() {
  for line in [
    "hire wolf 300 squad=loners skills=scout skills=cook",
    "hire skills=scout squad=loners pay=300 skills=cook wolf",
    "hire pay=300 name=wolf skills=scout skills=cook squad=loners",
  ] {
    assert_eq!(
      read(&Hire::signature(), line).unwrap().to_value(),
      json!({ "name": "wolf", "pay": 300, "squad": "loners", "skills": ["scout", "cook"] }),
      "{line}"
    );
  }

  assert_eq!(
    read(&Echo::signature(), "echo line=3").unwrap().to_value(),
    json!({ "line": "line=3" }),
    "a command that takes the rest of its line keeps its words"
  );
}

#[test]
fn refuses_a_name_given_twice_or_unknown_and_a_named_argument_given_by_place() {
  for (line, error) in [
    ("hire pay=1 pay=2", "pay is given twice"),
    ("hire wolf 300 loners", "'loners' is past what hire takes"),
    ("hire wolf pay=300 300", "'300' is past what hire takes"),
    ("hire wolf pay=much", "pay is a whole number, not 'much'"),
    ("hire wolf squad=", "squad is one word, not ''"),
  ] {
    assert_eq!(read(&Hire::signature(), line), Err(String::from(error)), "{line}");
  }

  assert!(read(&Hire::signature(), "hire rank=3").unwrap_err().contains("rank"));
}

#[test]
fn writes_an_argument_by_name_only_where_its_place_would_not_do() {
  for (value, line) in [
    (json!({ "name": "wolf", "pay": 300 }), "hire wolf 300"),
    (json!({ "pay": 300 }), "hire pay=300"),
    (
      json!({ "squad": "loners", "skills": ["scout", "cook"] }),
      "hire squad=loners skills=scout skills=cook",
    ),
  ] {
    let values: CommandValues = CommandValues::read_json(&Hire::signature(), &value).unwrap();

    assert_eq!(values.create_line(&Hire::signature()), line);
    assert_eq!(read(&Hire::signature(), line).unwrap(), values, "{line}");
  }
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
