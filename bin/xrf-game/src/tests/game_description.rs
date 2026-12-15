use clap::Parser;
use xrf_game_command::CommandAnswer;
use xrf_game_wire::{GameConsoleCommandDescription, GameDescription, GameDescriptionDigest};
use xrf_testing::SnapshotFile;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::console::commands::camera::game_camera_pose_answer::GameCameraPoseAnswer;
use crate::description::game_describer::GameDescriber;
use crate::tests::fixtures::console;

/// The description of `name` among `description`'s console commands.
fn find_command<'a>(description: &'a GameDescription, name: &str) -> &'a GameConsoleCommandDescription {
  description
    .console
    .commands
    .iter()
    .find(|command| command.name == name)
    .unwrap_or_else(|| panic!("{name} is described"))
}

#[test]
fn describes_every_command_a_console_line_runs_and_each_launch_option_alike_each_time() {
  let description: GameDescription = GameDescriber::describe();
  let mut registered: Vec<String> = console().list_commands().map(|command| command.name.clone()).collect();
  let described: Vec<&str> = description
    .console
    .commands
    .iter()
    .map(|command| command.name.as_str())
    .collect();

  registered.push(String::from("help"));
  registered.sort();

  assert_eq!(
    described, registered,
    "every registered command and the console's own help, by name"
  );
  assert_eq!(find_command(&description, "help").availability, "shipping");
  assert!(
    description
      .launch
      .options
      .iter()
      .any(|option| option.name == "root" && !option.is_flag),
    "{:?}",
    description.launch.options
  );
  assert_eq!(
    GameDescriptionDigest::of(&GameDescriber::describe()),
    GameDescriptionDigest::of(&description),
    "a build describes itself alike every time"
  );
}

/// Each command's exposure, input and answer are read from what the console registered, its declaration's, so the
/// bridge lists from the description a tool for each command a declaration exposes and for no other.
#[test]
fn describes_each_command_with_the_call_input_and_answer_it_was_registered_with() {
  let description: GameDescription = GameDescriber::describe();

  for info in console().list_infos() {
    let name: String = info.signature.format_name();
    let described: &GameConsoleCommandDescription = find_command(&description, &name);

    assert_eq!(
      described.exposure.as_deref(),
      info.signature.exposure.map(|exposure| exposure.call),
      "{name}"
    );
    assert_eq!(described.input, info.signature.create_schema(), "{name}");
    assert_eq!(described.answer, info.answer, "{name}");
  }

  let pose: &GameConsoleCommandDescription = find_command(&description, "camera pose");

  assert_eq!(
    pose.exposure.as_deref(),
    Some("pose"),
    "the call, the bridge's tool game_pose"
  );
  assert_eq!(pose.answer, Some(GameCameraPoseAnswer::create_schema()));
  assert_eq!(find_command(&description, "camera free").exposure, None);
  assert_eq!(find_command(&description, "camera free").answer, None);
}

#[test]
fn reads_help_as_a_verb_answered_in_place_of_a_game() {
  let parse = |words: &[&str]| GameArguments::try_parse_from(words).expect("the command line reads");

  assert_eq!(
    parse(&["xrf-game", "help", "--json"]).verb,
    Some(GameVerbArgument::Help { json: true })
  );
  assert_eq!(
    parse(&["xrf-game", "help"]).verb,
    Some(GameVerbArgument::Help { json: false })
  );
  assert_eq!(parse(&["xrf-game", "--start", "all"]).verb, None);
}

#[test]
fn writes_the_description_help_json_prints_as_its_pinned_file() {
  let mut written: Vec<u8> = Vec::new();

  GameDescriber::write_help(&mut written, true).expect("the description writes");

  let text: String = String::from_utf8(written).expect("the description is text");

  assert_eq!(
    serde_json::from_str::<GameDescription>(&text).expect("the description reads"),
    GameDescriber::describe()
  );
  SnapshotFile::new(
    concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/snapshots/game_description.json"),
    text,
  )
  .keep();
}
