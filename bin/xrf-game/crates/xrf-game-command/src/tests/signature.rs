use crate::availability::command_availability::CommandAvailability;
use crate::command_declaration::CommandDeclaration;
use crate::command_exposure::CommandExposure;
use crate::command_kind::CommandKind;
use crate::command_no_arguments::CommandNoArguments;
use crate::command_presence::CommandPresence;
use crate::command_real_bounds::CommandRealBounds;
use crate::command_signature::CommandSignature;
use crate::tests::fixtures::{Draw, Echo, EchoArguments, Give, Pose, Quit, WeatherSet};
use crate::values::command_values::CommandValues;

#[test]
fn writes_help_and_usage_in_the_console_s_format() {
  assert_eq!(
    Pose::signature().describe(),
    vec![String::from(
      "pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade] - stands the actor at x y z in metres, looking at the target or \
       as the view faces, as a recorded command; with free, the free camera instead, the actor standing where it was; \
       with fade, the view black across the jump until it is drawn whole, at most 1 s; as the bridge's pose, to its \
       bounds"
    )],
    "a declared usage stands in for the derived one, a keyword's is its name"
  );
  assert_eq!(
    Draw::signature().describe(),
    vec![
      String::from(
        "draw [kind] [on|off] - lists what the view can draw of A-Life and the level, with its colours; with a kind \
         draws it or stops, on or off as given"
      ),
      String::from("kind: squads, smarts, switch, graph, volumes, ladders"),
      String::from("switch: on, off"),
    ],
    "a choice and a switch list their values, as `help draw` does"
  );
  assert_eq!(
    Give::signature().format_help(),
    "give [sections...] - gives the sections"
  );
}

#[test]
fn names_a_group_s_verb_after_its_noun() {
  let signature: CommandSignature = WeatherSet::signature();

  assert_eq!(signature.format_name(), "weather set");
  assert_eq!(
    signature.format_help(),
    "weather set <cycle> [cut] - plays a weather cycle, fading over unless cut"
  );
  assert_eq!(
    signature.arguments[0].kind,
    CommandKind::Supplied {
      list: "weather_cycles",
      most: CommandKind::LONGEST_WORD,
    }
  );
  assert_eq!(signature.describe().len(), 1, "a supplied list is the host's to offer");
}

#[test]
fn derives_each_argument_s_kind_presence_and_help_from_its_field() {
  let pose: CommandSignature = Pose::signature();
  let echo: CommandSignature = Echo::signature();

  assert_eq!(
    pose.arguments[0].kind,
    CommandKind::Point(CommandRealBounds {
      is_single: true,
      ..CommandRealBounds::new(-100_000.0, 100_000.0)
    })
  );
  assert_eq!(pose.arguments[1].presence, CommandPresence::Optional);
  assert_eq!(pose.arguments[2].kind, CommandKind::Flag);
  assert_eq!(
    pose.arguments[2].help, "Stand a free camera there, the actor left standing",
    "a doc's lines join into one"
  );
  assert_eq!(echo.arguments[0].kind, CommandKind::Whole { min: 1, max: 10 });
  assert_eq!(
    echo.arguments[1].kind,
    CommandKind::Real(CommandRealBounds::new(0.0, 1.0))
  );
  assert_eq!(echo.arguments[2].kind, CommandKind::Rest { most: 64 });
  assert_eq!(echo.arguments[2].presence, CommandPresence::Required);
  assert_eq!(Give::signature().arguments[0].presence, CommandPresence::Repeated);
}

#[test]
fn holds_a_whole_number_type_s_range_to_what_json_carries() {
  assert_eq!(
    CommandKind::of_whole(i128::from(u64::MIN), i128::from(u64::MAX)),
    CommandKind::Whole {
      min: 0,
      max: CommandKind::MOST_WHOLE,
    }
  );
}

#[test]
fn reads_exposure_from_the_declaration() {
  assert_eq!(Pose::signature().exposure, Some(CommandExposure { call: "pose" }));
  assert_eq!(
    Draw::signature().exposure,
    None,
    "a command is not exposed unless declared so"
  );
}

#[test]
fn reads_the_availability_each_declaration_states() {
  assert_eq!(Pose::signature().availability, CommandAvailability::Development);
  assert_eq!(Draw::signature().availability, CommandAvailability::Development);
  assert_eq!(Echo::signature().availability, CommandAvailability::Release);
  assert_eq!(
    [CommandAvailability::Release, CommandAvailability::Development]
      .map(|availability| serde_json::to_value(availability).expect("an availability writes")),
    [serde_json::json!("release"), serde_json::json!("development")],
    "written by its lowercase name"
  );
}

/// A line every run holds is built only for a `Release` declaration: `create_release_line` is the line `create_line`
/// writes, and a `Development` one (`Pose`) has none, which the compiler refuses.
#[test]
fn builds_a_release_line_as_its_line() {
  let arguments: EchoArguments = EchoArguments {
    times: Some(2),
    volume: None,
    line: String::from("hello there"),
  };

  assert_eq!(
    Echo::create_release_line(&arguments).expect("a line"),
    Echo::create_line(&arguments).expect("a line")
  );
}

#[test]
fn takes_no_argument_where_its_arguments_are_none() {
  let signature: CommandSignature = Quit::signature();

  assert_eq!(signature.format_help(), "quit - quits the game");
  assert_eq!(signature.create_schema()["properties"], serde_json::json!({}));
  assert_eq!(
    CommandValues::read_words(&signature, " ").map(|values| values.create_line(&signature)),
    Ok(String::from("quit"))
  );
  assert_eq!(
    CommandValues::read_words(&signature, "now").map_err(|refusal| refusal.to_string()),
    Err(String::from("'now' is past what quit takes"))
  );
  assert_eq!(Quit::create_line(&CommandNoArguments {}), Ok(String::from("quit")));
}
