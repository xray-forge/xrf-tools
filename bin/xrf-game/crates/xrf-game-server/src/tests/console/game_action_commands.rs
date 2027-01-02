use std::ops::Bound;

use serde_json::json;
use xrf_game_command::{CommandKind, CommandSignature, CommandValues};
use xrf_game_console::ConsoleAnswer;
use xrf_game_definition::{DefinitionBounds, DefinitionFieldSchema};
use xrf_game_script::{GameActionCommand, GameFunctionKind, GameFunctions};
use xrf_game_state::fixtures::fixture_states::{player_id, walking_state};

use crate::console::commands::action::game_action_argument::GameActionArgument;
use crate::console::commands::action::game_action_commands::GameActionCommands;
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
      "action add_fact <fact> <amount>",
      "action apply_effect <object> <effect>",
      "action attack <object> <target>",
      "action cancel_event <event> [subject]",
      "action clear_effects <object>",
      "action emit_event <event> [delay=<delay>] [<name>=<value>...]",
      "action enter_state <state_machine> [state] [number=<number>] [object]",
      "action explode <explosive> <x> <y> <z> [attacker]",
      "action give_item <object> <item>",
      "action give_loadout <object> <loadout> [on|off]",
      "action give_money <object> <amount>",
      "action hit <object> <damage_type> [power] [bone] [armor_piercing] [attacker]",
      "action increment_fact <fact>",
      "action knock_down <object> <x> <y> <z> [space]",
      "action launch <object> <x> <y> <z> [space]",
      "action remove_effect <object> <effect>",
      "action resurrect <object> [health]",
      "action set_attribute <object> <attribute> <value>",
      "action set_fact <fact> [value]",
      "action set_health <object> <health>",
      "action spawn <creature> [<x> <y> <z>]",
      "action stagger <object>",
      "action start_quest <quest> [<name>=<value>...]",
      "action start_state_machine <state_machine> [object]",
      "action stop_attack <object>",
      "action stop_patrol <object>",
      "action take_money <object> <amount>",
      "action throw <projectile> [speed]",
      "action walk_patrol <object> <patrol> [route]",
    ]
  );
}

#[test]
fn gives_every_action_a_command() {
  let named: Vec<&str> = GameActionSignature::list()
    .iter()
    .map(|action| action.get_signature().name)
    .collect();
  let declared: Vec<&str> = GameFunctions::list()
    .iter()
    .filter(|function| function.kind == GameFunctionKind::Action)
    .map(|function| function.name)
    .collect();

  assert_eq!(named, declared);
}

#[test]
fn leaves_the_names_of_a_call_s_own_fields_to_it() {
  for action in GameFunctions::list() {
    let is_taken: bool = action
      .parameters
      .fields
      .iter()
      .any(|field| ["action", "entity", "object"].contains(&field.name));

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
  assert_eq!(
    create(DefinitionFieldSchema::new::<String>("name", "Name.")),
    Some(CommandKind::Text {
      most: CommandKind::LONGEST_WORD
    })
  );
}

#[test]
fn writes_the_same_call_from_a_line_and_from_values() {
  let launch: &GameActionSignature = find("launch");
  let signature: &CommandSignature = launch.get_signature();
  let line: CommandValues = CommandValues::read_words(signature, "12 0.1 -6 3.5 LOCAL").expect("a line");
  let values: CommandValues = CommandValues::read_json(
    signature,
    &json!({ "object": "12", "velocity": [0.1, -6, 3.5], "space": "local" }),
  )
  .expect("values");

  assert_eq!(
    launch.create_command(&line),
    Ok(
      GameActionCommand::new("launch")
        .with_object(12)
        .with_parameter("velocity", "0.1, -6, 3.5")
        .with_parameter("space", "local")
    )
  );
  assert_eq!(launch.create_command(&line), launch.create_command(&values));
  assert!(CommandValues::read_words(signature, "12 0 51 0").is_err());
}

#[test]
fn writes_the_line_that_runs_an_action_with_values() {
  let create = GameActionCommands::create_line;

  assert_eq!(
    create("give_item", &json!({ "object": "actor", "item": "medkit" })),
    Ok(String::from("action give_item actor medkit"))
  );
  assert_eq!(
    create("give_itm", &json!({})),
    Err(String::from("no action is named 'give_itm'"))
  );
  assert!(create("give_item", &json!({ "object": "7" })).is_err());
}

#[test]
fn writes_named_values_as_words_and_as_a_list() {
  let emit: &GameActionSignature = find("emit_event");
  let signature: &CommandSignature = emit.get_signature();
  let read = |line: &str| emit.create_command(&CommandValues::read_words(signature, line).expect("a line"));
  let values: CommandValues = CommandValues::read_json(
    signature,
    &json!({ "event": "death", "fields": ["subject=7", "killer=actor"] }),
  )
  .expect("values");
  let command: GameActionCommand = GameActionCommand::new("emit_event")
    .with_parameter("event", "death")
    .with_parameter("fields.subject", "7")
    .with_parameter("fields.killer", "actor");

  assert_eq!(read("death subject=7 killer=actor"), Ok(command.clone()));
  assert_eq!(emit.create_command(&values), Ok(command));
  assert_eq!(
    read("death 7"),
    Err(String::from("'7' does not read: write name=value"))
  );

  let delayed: GameActionCommand = GameActionCommand::new("emit_event")
    .with_parameter("event", "death")
    .with_parameter("fields.subject", "7")
    .with_parameter("delay", "2.5");

  for line in ["death subject=7 delay=2.5", "death delay=2.5 subject=7"] {
    assert_eq!(read(line), Ok(delayed.clone()), "{line}");
  }

  assert_eq!(
    read("death subject=7 subject=3"),
    Err(String::from("'subject' is given twice"))
  );
}

#[test]
fn writes_a_switch_as_a_definition_writes_a_boolean() {
  let give: &GameActionSignature = find("give_loadout");
  let values: CommandValues = CommandValues::read_words(give.get_signature(), "7 rich on").expect("a line");

  assert_eq!(
    give.create_command(&values),
    Ok(
      GameActionCommand::new("give_loadout")
        .with_object(7)
        .with_parameter("loadout", "rich")
        .with_parameter("is_replacing", "true")
    )
  );
}

#[test]
fn tells_while_paused_that_an_action_is_only_sent() {
  let mut console: ServerConsole = ServerConsole::over(walking_state());
  let player: u64 = player_id().get_raw();

  wait_line(&mut console.ask("pause on"));

  assert_eq!(
    wait_line(&mut console.ask(&format!("action launch {player} 0 3 0"))).lines[0],
    "Action launch is sent"
  );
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

  let refused: ConsoleAnswer = answer(String::from("action stagger actor"));

  assert!(refused.is_failed);
  assert_eq!(
    refused.lines,
    [format!(
      "Not taken: object {player} never staggers: its entity defines no stagger"
    )]
  );
}
