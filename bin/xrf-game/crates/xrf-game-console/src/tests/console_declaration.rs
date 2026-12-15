use serde::{Deserialize, Serialize};
use serde_json::json;
use xrf_game_command::{
  CommandAnswer, CommandAnswering, CommandArguments, CommandAvailability, CommandDeclaration, CommandValues,
  Development, Release,
};

use crate::console_answer::ConsoleAnswer;
use crate::console_choice::ConsoleChoice;
use crate::console_command::ConsoleCommand;
use crate::console_command_info::ConsoleCommandInfo;
use crate::console_context::ConsoleContext;
use crate::console_declaration::ConsoleDeclaration;
use crate::console_family::ConsoleFamily;
use crate::console_help_command::ConsoleHelpCommand;
use crate::console_registry::ConsoleRegistry;
use crate::console_reply::ConsoleReply;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;

/// Context counting nudges, with no variables, listing the targets `aim` takes where it knows them, in a development
/// run unless `is_release`.
#[derive(Default)]
struct Nudged {
  count: u32,
  targets: Option<Vec<ConsoleValue>>,
  is_release: bool,
}

impl ConsoleContext for Nudged {
  fn is_development(&self) -> bool {
    !self.is_release
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    Vec::new()
  }

  fn set_variable(&mut self, name: &str, _value: &str) -> ConsoleAnswer {
    ConsoleAnswer::fail(format!("no variable {name}"))
  }

  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    match list {
      Aim::TARGETS => self.targets.clone(),
      _ => None,
    }
  }
}

impl ConsoleFamily for Nudged {
  type Context<'a> = Self;
}

/// `nudge [on|off] [times]`: a listed switch, then a bounded count.
struct Nudge;

impl CommandDeclaration for Nudge {
  const NAME: &'static str = "nudge";
  const ABOUT: &'static str = "nudges the counter";

  type Availability = Development;
  type Arguments = NudgeArguments;
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct NudgeArguments {
  /// Whether it shows
  switch: Option<bool>,
  /// How many times, one unless given
  #[argument(min = 1, max = 9)]
  times: Option<u32>,
}

impl ConsoleDeclaration<Nudged> for Nudge {
  fn run(nudged: &mut Nudged, arguments: NudgeArguments) -> ConsoleReply {
    nudged.count += arguments.times.unwrap_or(1);

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!(
      "nudged to {} {:?}",
      nudged.count, arguments.switch
    )]))
  }
}

/// `shove <distance>`, a required count.
struct Shove;

impl CommandDeclaration for Shove {
  const NAME: &'static str = "shove";
  const ABOUT: &'static str = "shoves the counter";

  type Availability = Development;
  type Arguments = ShoveArguments;
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct ShoveArguments {
  /// How far
  #[argument(min = 1, max = 3)]
  distance: u32,
}

/// What `shove` answers beside its lines.
#[derive(Serialize, CommandAnswer)]
struct ShoveAnswer {
  /// The count shoved to
  count: u32,
}

impl CommandAnswering for Shove {
  type Answer = ShoveAnswer;
}

impl ConsoleDeclaration<Nudged> for Shove {
  fn run(nudged: &mut Nudged, arguments: ShoveArguments) -> ConsoleReply {
    nudged.count += arguments.distance;

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!("shoved to {}", nudged.count)]))
  }
}

/// `steer <heading> [gear] [on|off]`: a count, a choice declared unlisted, then a listed switch.
struct Steer;

impl CommandDeclaration for Steer {
  const NAME: &'static str = "steer";
  const ABOUT: &'static str = "steers the counter";

  type Availability = Release;
  type Arguments = SteerArguments;
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct SteerArguments {
  /// Where to
  heading: u32,
  /// How hard, listed nowhere
  #[argument(choice, unlisted)]
  gear: Option<SteerGear>,
  /// Whether it shows
  switch: Option<bool>,
}

/// How hard `steer` steers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SteerGear {
  Low,
  High,
}

impl ConsoleDeclaration<Nudged> for Steer {
  fn run(nudged: &mut Nudged, arguments: SteerArguments) -> ConsoleReply {
    nudged.count = arguments.heading;

    ConsoleReply::Now(ConsoleAnswer::succeed(Vec::new()))
  }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct AimArguments {
  /// What to aim at
  #[argument(supplied = Aim::TARGETS)]
  target: String,
}

/// `aim <target>`: a word of a list the context supplies.
struct Aim;

impl Aim {
  /// The supplied list of what `aim` takes.
  const TARGETS: &'static str = "targets";
}

impl CommandDeclaration for Aim {
  const NAME: &'static str = "aim";
  const ABOUT: &'static str = "aims the counter";

  type Availability = Development;
  type Arguments = AimArguments;
}

impl ConsoleDeclaration<Nudged> for Aim {
  fn run(_: &mut Nudged, arguments: AimArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!("aimed at {}", arguments.target)]))
  }
}

fn create_registry() -> ConsoleRegistry<Nudged> {
  ConsoleRegistry::default()
    .with(ConsoleCommand::of::<Nudge>())
    .with(ConsoleCommand::of::<Shove>())
    .with(ConsoleCommand::of::<Steer>())
    .with(ConsoleCommand::of::<Aim>())
}

/// The answer to `reply`, which every command here gives at once.
fn read_now(reply: ConsoleReply) -> ConsoleAnswer {
  match reply {
    ConsoleReply::Now(answer) => answer,
    ConsoleReply::Later(_) => panic!("answered later"),
  }
}

#[test]
fn writes_a_declared_commands_help_and_listed_values_from_its_signature() {
  let registry: ConsoleRegistry<Nudged> = create_registry();
  let mut nudged: Nudged = Nudged::default();

  assert_eq!(
    read_now(registry.execute(&mut nudged, "help nudge")).lines,
    ["nudge [on|off] [times] - nudges the counter", "switch: on, off"]
  );
  assert_eq!(
    read_now(registry.execute(&mut nudged, "help shove")).lines,
    ["shove <distance> - shoves the counter"]
  );
  assert_eq!(
    registry.complete(&nudged, "nudge o").choices,
    [
      ConsoleChoice {
        name: String::from("on"),
        hint: String::from("switches it on"),
        line: String::from("nudge on "),
      },
      ConsoleChoice {
        name: String::from("off"),
        hint: String::from("switches it off"),
        line: String::from("nudge off "),
      },
    ]
  );
}

#[test]
fn completes_past_an_unlisted_argument_at_the_words_position() {
  let registry: ConsoleRegistry<Nudged> = create_registry();
  let mut nudged: Nudged = Nudged::default();

  assert_eq!(
    read_now(registry.execute(&mut nudged, "help steer")).lines,
    [
      "steer <heading> [gear] [on|off] - steers the counter",
      "switch: on, off"
    ],
    "an unlisted argument lists no values"
  );
  assert_eq!(
    registry.complete(&nudged, "steer 3 ").choices,
    [],
    "an unlisted argument offers none"
  );
  assert_eq!(
    registry.complete(&nudged, "steer 3 low o").choices,
    [
      ConsoleChoice {
        name: String::from("on"),
        hint: String::from("switches it on"),
        line: String::from("steer 3 low on "),
      },
      ConsoleChoice {
        name: String::from("off"),
        hint: String::from("switches it off"),
        line: String::from("steer 3 low off "),
      },
    ],
    "the switch after it keeps its position"
  );
}

#[test]
fn runs_a_declared_commands_line_read_into_its_arguments() {
  let registry: ConsoleRegistry<Nudged> = create_registry();
  let mut nudged: Nudged = Nudged::default();

  for (line, answer) in [
    ("nudge", "nudged to 1 None"),
    ("nudge ON 3", "nudged to 4 Some(true)"),
    // The switch passed over, as the count takes the word.
    ("nudge 2", "nudged to 6 None"),
    ("shove 3", "shoved to 9"),
  ] {
    assert_eq!(
      read_now(registry.execute(&mut nudged, line)),
      ConsoleAnswer::succeed(vec![String::from(answer)]),
      "{line}"
    );
  }
}

#[test]
fn answers_a_refused_line_in_the_models_words() {
  let registry: ConsoleRegistry<Nudged> = create_registry();
  let mut nudged: Nudged = Nudged::default();

  for (line, refusal) in [
    // A word no argument takes is refused by the first that could have taken it.
    ("nudge 10", "'10' is neither on nor off"),
    ("nudge on 10", "times is 10, past its bounds 1 to 9"),
    ("nudge on 2 3", "'3' is past what nudge takes"),
    ("shove", "shove needs its distance: shove <distance>"),
    ("shove 4", "distance is 4, past its bounds 1 to 3"),
    ("shove 2 far", "'far' is past what shove takes"),
  ] {
    assert_eq!(
      read_now(registry.execute(&mut nudged, line)),
      ConsoleAnswer::fail(refusal),
      "{line}"
    );
  }

  assert_eq!(nudged.count, 0, "a refused line runs nothing");
}

#[test]
fn runs_a_declared_command_from_values_with_no_line() {
  let registry: ConsoleRegistry<Nudged> = create_registry();
  let mut nudged: Nudged = Nudged::default();
  let values: CommandValues =
    CommandValues::read_json(&Nudge::signature(), &json!({ "times": 3, "switch": false })).expect("values");

  assert_eq!(
    read_now(registry.execute_values(&mut nudged, "nudge", &values)),
    ConsoleAnswer::succeed(vec![String::from("nudged to 3 Some(false)")])
  );
  // Values read against another signature are refused as its arguments' type reads them.
  assert_eq!(
    read_now(registry.execute_values(&mut nudged, "shove", &values)),
    ConsoleAnswer::fail("shove's arguments do not read: missing field `distance`")
  );
  assert_eq!(
    read_now(registry.execute_values(&mut nudged, "nosuch", &values)),
    ConsoleAnswer::fail("Unknown command 'nosuch'; `help` lists them")
  );
  assert_eq!(nudged.count, 3);
}

#[test]
fn lists_each_commands_availability_as_its_declaration_states_it() {
  let registry: ConsoleRegistry<Nudged> = create_registry();
  let availabilities: Vec<(&str, CommandAvailability)> = registry
    .list_commands()
    .map(|command| (command.name.as_str(), command.availability))
    .collect();

  assert_eq!(
    availabilities,
    [
      ("aim", CommandAvailability::Development),
      ("nudge", CommandAvailability::Development),
      ("shove", CommandAvailability::Development),
      ("steer", CommandAvailability::Release),
    ]
  );
}

#[test]
fn accounts_for_every_command_a_line_runs_as_declared_the_built_in_help_among_them() {
  let registry: ConsoleRegistry<Nudged> = create_registry().with(ConsoleCommand::answering::<Shove>());
  let infos: Vec<ConsoleCommandInfo> = registry.list_infos();
  let names: Vec<String> = infos.iter().map(|info| info.signature.format_name()).collect();

  assert_eq!(names, ["aim", "help", "nudge", "shove", "steer"], "by whole name");
  assert_eq!(infos[1].signature, ConsoleHelpCommand::signature());
  assert_eq!(infos[2].signature, Nudge::signature());
  assert_eq!(
    infos[2].answer, None,
    "a command declaring no answer answers lines alone"
  );
  assert_eq!(infos[3].answer, Some(ShoveAnswer::create_schema()));
  assert_eq!(
    registry.find_signature("nudge"),
    Some(Nudge::signature()),
    "a call's values are read against the signature its name finds"
  );
  assert_eq!(registry.find_signature("help"), Some(ConsoleHelpCommand::signature()));
  assert_eq!(registry.find_signature("nosuch"), None);
}

#[test]
fn helps_completes_and_holds_a_supplied_word_to_the_values_the_context_lists() {
  let registry: ConsoleRegistry<Nudged> = create_registry();
  let mut unknowing: Nudged = Nudged::default();

  assert_eq!(
    read_now(registry.execute(&mut unknowing, "help aim")).lines,
    [
      "aim <target> - aims the counter",
      "target: one of the targets, none listed now"
    ],
    "a list the context gives none of now is named"
  );
  assert_eq!(
    read_now(registry.execute(&mut unknowing, "aim Far")),
    ConsoleAnswer::succeed(vec![String::from("aimed at Far")]),
    "and its word is taken as given, for the command to check"
  );

  let mut knowing: Nudged = Nudged {
    targets: Some(vec![
      ConsoleValue::new("near", "Close by"),
      ConsoleValue::new("far", ""),
    ]),
    ..Nudged::default()
  };

  assert_eq!(
    read_now(registry.execute(&mut knowing, "help aim")).lines,
    ["aim <target> - aims the counter", "target: near, far"]
  );
  assert_eq!(registry.complete(&knowing, "aim n").choices[0].hint, "Close by");
  assert_eq!(registry.complete(&knowing, "aim F").line, "aim far ");
  assert_eq!(
    read_now(registry.execute(&mut knowing, "aim FAR")),
    ConsoleAnswer::succeed(vec![String::from("aimed at far")]),
    "a word in any case, held as the list spells it"
  );
  assert_eq!(
    read_now(registry.execute(&mut knowing, "aim mid")),
    ConsoleAnswer::fail("'mid' is no target: one of near, far")
  );

  let exact: CommandValues = CommandValues::read_json(&Aim::signature(), &json!({ "target": "far" })).expect("values");
  let cased: CommandValues = CommandValues::read_json(&Aim::signature(), &json!({ "target": "FAR" })).expect("values");

  assert_eq!(
    read_now(registry.execute_values(&mut knowing, "aim", &exact)),
    ConsoleAnswer::succeed(vec![String::from("aimed at far")])
  );
  assert_eq!(
    read_now(registry.execute_values(&mut knowing, "aim", &cased)),
    ConsoleAnswer::fail("'FAR' is no target: one of near, far"),
    "values name a supplied word exactly"
  );
}

#[test]
fn refuses_a_development_command_in_a_release_run_before_any_word_and_runs_it_in_a_development_one() {
  let registry: ConsoleRegistry<Nudged> = create_registry().with(ConsoleCommand::answering::<Shove>());
  let mut release: Nudged = Nudged {
    is_release: true,
    ..Nudged::default()
  };
  let refused: ConsoleAnswer =
    ConsoleAnswer::fail("'nudge' is a development command; this run started without --development");

  // Words its signature would refuse are never read.
  for line in ["nudge", "nudge on 3", "nudge 10"] {
    assert_eq!(read_now(registry.execute(&mut release, line)), refused, "{line}");
  }

  let nudge: CommandValues = CommandValues::read_json(&Nudge::signature(), &json!({ "times": 3 })).expect("values");
  let shove: CommandValues = CommandValues::read_json(&Shove::signature(), &json!({ "distance": 2 })).expect("values");

  assert_eq!(
    read_now(registry.execute_values(&mut release, "nudge", &nudge)),
    refused
  );
  assert_eq!(
    read_now(registry.execute_values(&mut release, "shove", &shove)),
    ConsoleAnswer::fail("'shove' is a development command; this run started without --development"),
    "a command answering a typed answer is held alike"
  );
  assert_eq!(
    read_now(registry.execute(&mut release, "steer 4")),
    ConsoleAnswer::succeed(Vec::new()),
    "a release command runs in every run"
  );
  assert_eq!(release.count, 4, "no development command ran");

  let mut development: Nudged = Nudged::default();

  assert_eq!(
    read_now(registry.execute(&mut development, "nudge on 3")),
    ConsoleAnswer::succeed(vec![String::from("nudged to 3 Some(true)")])
  );
  assert_eq!(
    read_now(registry.execute_values(&mut development, "nudge", &nudge)),
    ConsoleAnswer::succeed(vec![String::from("nudged to 6 None")])
  );
  assert_eq!(
    read_now(registry.execute_values(&mut development, "shove", &shove)),
    ConsoleAnswer::succeed(vec![String::from("shoved to 8")])
  );
}

#[test]
fn lists_every_command_in_a_release_runs_help_marking_the_development_ones() {
  let registry: ConsoleRegistry<Nudged> = create_registry();
  let mut release: Nudged = Nudged {
    is_release: true,
    ..Nudged::default()
  };

  assert_eq!(
    read_now(registry.execute(&mut release, "help")).lines,
    [
      "help [name] - the commands; with a command's or a variable's name, what it takes",
      "aim <target> (development) - aims the counter",
      "nudge [on|off] [times] (development) - nudges the counter",
      "shove <distance> (development) - shoves the counter",
      "steer <heading> [gear] [on|off] - steers the counter",
      "<variable> shows it, <variable> <value> sets it",
    ]
  );
  assert_eq!(
    read_now(registry.execute(&mut release, "help nudge")).lines,
    [
      "nudge [on|off] [times] (development) - nudges the counter",
      "switch: on, off",
      "'nudge' is a development command; this run started without --development",
    ]
  );
  assert_eq!(
    read_now(registry.execute(&mut release, "help steer")).lines,
    [
      "steer <heading> [gear] [on|off] - steers the counter",
      "switch: on, off"
    ],
    "a release command is marked nowhere"
  );
  assert_eq!(
    read_now(registry.execute(&mut Nudged::default(), "help")).lines[1],
    "aim <target> - aims the counter",
    "nor is any in a development run"
  );
}
