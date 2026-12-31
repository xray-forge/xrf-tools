use std::ops::Bound;

use serde_json::json;
use xrf_game_command::{CommandKind, CommandSignature, CommandValues};
use xrf_game_console::ConsoleAnswer;
use xrf_game_definition::{DefinitionBounds, DefinitionFieldSchema};
use xrf_game_script::{GameActionCommand, GameFunctionKind, GameFunctions};
use xrf_game_state::fixtures::fixture_states::{player_id, walking_state};

use crate::console::commands::action::game_action_argument::GameActionArgument;
use crate::console::commands::action::game_action_signature::GameActionSignature;
use crate::fixtures::fixture_server::wait_line;
use crate::tests::fixtures::ServerConsole;

fn find(name: &str) -> &'static GameActionSignature {
  GameActionSignature::list()
    .iter()
    .find(|action| action.get_signature().name == name)
    .unwrap_or_else(|| panic!("{name} has a command"))
}

#[test]
fn declares_a_command_by_the_parameters_of_its_action() {
  let usages: Vec<String> = GameActionSignature::list()
    .iter()
    .map(|action| {
      let signature: &CommandSignature = action.get_signature();

      format!("{} {}", signature.format_name(), signature.format_usage())
    })
    .collect();

  assert_eq!(
    usages,
    [
      "action knock_down <object> <x> <y> <z> [space]",
      "action launch <object> <x> <y> <z> [space]",
      "action set_health <object> <health>",
      "action stagger <object>",
    ]
  );
}

#[test]
fn leaves_the_name_of_the_object_to_the_command() {
  for action in GameFunctions::list() {
    let is_taken: bool = action.parameters.fields.iter().any(|field| field.name == "object");

    assert!(action.kind != GameFunctionKind::Action || !is_taken, "{}", action.name);
  }
}

#[test]
fn takes_the_numbers_that_a_parameter_takes() {
  let bounds = |min, max| DefinitionBounds { min, max };
  let create = |field: DefinitionFieldSchema| GameActionArgument::create(&field).map(|argument| argument.kind);
  let whole = DefinitionFieldSchema::new::<u8>("count", "Count.");
  let real = DefinitionFieldSchema::new::<f32>("share", "Share.");

  assert_eq!(create(whole), Some(CommandKind::Whole { min: 0, max: 255 }));
  assert_eq!(
    create(whole.with_bounds(bounds(Bound::Excluded(0.0), Bound::Excluded(10.0)))),
    Some(CommandKind::Whole { min: 1, max: 9 })
  );
  assert_eq!(
    create(whole.with_bounds(bounds(Bound::Included(0.5), Bound::Unbounded))),
    Some(CommandKind::Whole { min: 1, max: 255 })
  );

  assert_eq!(
    create(whole.with_bounds(bounds(Bound::Excluded(1e19), Bound::Unbounded))),
    Some(CommandKind::Whole {
      min: i64::MAX,
      max: 255
    })
  );

  let Some(CommandKind::Real(share)) = create(real.with_bounds(bounds(Bound::Excluded(0.0), Bound::Included(0.1))))
  else {
    panic!("a real number");
  };

  assert!(share.contains(share.hold(0.1)));
  assert!(!share.contains(0.0));
  assert_eq!(
    create(DefinitionFieldSchema::new::<bool>("is_loud", "Whether.")),
    Some(CommandKind::Switch)
  );
  assert_eq!(create(DefinitionFieldSchema::new::<String>("name", "Name.")), None);
}

#[test]
fn writes_the_same_call_from_a_line_and_from_values() {
  let launch: &GameActionSignature = find("launch");
  let signature: &CommandSignature = launch.get_signature();
  let line: CommandValues = CommandValues::read_words(signature, "12 0.1 -6 3.5 LOCAL").expect("a line");
  let values: CommandValues = CommandValues::read_json(
    signature,
    &json!({ "object": 12, "velocity": [0.1, -6, 3.5], "space": "local" }),
  )
  .expect("values");

  assert_eq!(
    launch.create_command(&line),
    GameActionCommand::new("launch", Some(12))
      .with_parameter("velocity", "0.1, -6, 3.5")
      .with_parameter("space", "local")
  );
  assert_eq!(launch.create_command(&line), launch.create_command(&values));
  assert!(CommandValues::read_words(signature, "12 0 51 0").is_err());
}

#[test]
fn runs_an_action_from_a_line_and_answers_its_error() {
  let mut console: ServerConsole = ServerConsole::over(walking_state());
  let mut answer = |line: String| -> ConsoleAnswer { wait_line(&mut console.ask(&line)) };
  let player: u64 = player_id().get_raw();

  assert_eq!(
    answer(format!("action launch {player} 0 3 0")).lines,
    ["Action launch is done"]
  );

  let refused: ConsoleAnswer = answer(format!("action stagger {player}"));

  assert!(refused.is_failed);
  assert_eq!(
    refused.lines,
    [format!(
      "Not taken: object {player} never staggers: its entity defines no stagger"
    )]
  );
}
