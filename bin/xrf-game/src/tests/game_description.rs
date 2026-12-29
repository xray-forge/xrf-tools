use std::path::Path;

use clap::Parser;
use serde_json::json;
use xrf_game_settings::GameSettings;
use xrf_game_wire::{
  GameAvailability, GameConsoleCommandDescription, GameDescription, GameDescriptionDigest, GameLaunchOptionDescription,
  GameLaunchVerbDescription, GameSettingDescription, GameSettingsDescription,
};
use xrf_testing::SnapshotFile;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::description::game_describer::GameDescriber;
use crate::launch::windowed::game_development_option::GameDevelopmentOption;
use crate::tests::fixtures::console;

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
  let registered: Vec<String> = console()
    .list_infos()
    .into_iter()
    .map(|info| info.signature.format_name())
    .collect();
  let described: Vec<&str> = description
    .console
    .commands
    .iter()
    .map(|command| command.name.as_str())
    .collect();

  assert_eq!(
    described, registered,
    "every command a line runs, the console's own help among them, by name"
  );
  assert_eq!(
    find_command(&description, "help").availability,
    GameAvailability::Release
  );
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

#[test]
fn describes_every_setting_with_its_schema_and_its_default_in_each_preset() {
  let settings: GameSettingsDescription = GameDescriber::describe().settings;
  let find = |name: &str| -> &GameSettingDescription {
    settings
      .settings
      .iter()
      .find(|setting| setting.name == name)
      .unwrap_or_else(|| panic!("{name} is described"))
  };

  assert_eq!(settings.presets, ["high", "ultra"]);
  assert_eq!(settings.default_preset, "high");
  assert_eq!(
    settings
      .settings
      .iter()
      .map(|setting| setting.name.as_str())
      .collect::<Vec<&str>>(),
    GameSettings::default()
      .get_entries()
      .iter()
      .map(|entry| entry.path.as_str())
      .collect::<Vec<&str>>(),
    "every setting the console lists, in its order"
  );
  assert!(
    settings
      .settings
      .iter()
      .all(|setting| setting.defaults.len() == settings.presets.len()),
    "a default in each preset"
  );
  assert_eq!(
    find("input.sensitivity").schema,
    json!({ "type": "number", "minimum": 0.00001, "maximum": 0.1 }),
    "the bounds as declared, not widened from `f32`"
  );
  assert_eq!(
    find("window.mode").schema,
    json!({ "type": "string", "enum": ["windowed", "fullscreen"] })
  );
  assert!(
    settings.settings.iter().all(|setting| {
      let names: Vec<&str> = setting.words.iter().map(|word| word.name.as_str()).collect();

      setting
        .schema
        .get("enum")
        .map_or(names.is_empty(), |words| *words == json!(names))
    }),
    "each word of a choice explained, and no other setting's"
  );
  assert_eq!(
    find("render.frame_rate.background_limit").unset.as_deref(),
    Some("the foreground limit")
  );
  assert_eq!(find("view.shadows.sway_rates").defaults["ultra"], "60, 60, 30, 30");
  assert_eq!(
    find("audio.volumes.music").about,
    "A level's music tracks.",
    "its field's doc comment"
  );
}

#[test]
fn describes_each_verb_with_its_arguments_in_order_and_only_the_options_its_run_serves() {
  let description: GameDescription = GameDescriber::describe();
  let find = |name: &str| -> &GameLaunchVerbDescription {
    description
      .launch
      .verbs
      .iter()
      .find(|verb| verb.name == name)
      .unwrap_or_else(|| panic!("{name} is described"))
  };
  let names = |options: &[GameLaunchOptionDescription]| -> Vec<String> {
    options.iter().map(|option| option.name.clone()).collect()
  };

  assert_eq!(
    description
      .launch
      .verbs
      .iter()
      .map(|verb| verb.name.as_str())
      .collect::<Vec<&str>>(),
    [
      "start",
      "load",
      "replay",
      "verify",
      "console",
      "validate-configs",
      "import-xray-definitions",
      "export-shaders",
      "help"
    ]
  );

  let start: &GameLaunchVerbDescription = find("start");

  assert_eq!(names(&start.arguments), ["spawn", "seed", "difficulty"]);
  assert_eq!(
    start
      .arguments
      .iter()
      .map(|argument| argument.is_required)
      .collect::<Vec<bool>>(),
    [false, false, false]
  );
  // The difficulty's values are its serde names, as the console's choice lists them.
  assert_eq!(
    start.arguments[2].possible_values,
    ["novice", "stalker", "veteran", "master"]
  );
  assert!(!start.about.is_empty());

  for windowed in ["start", "load", "replay"] {
    assert!(
      names(&find(windowed).options).contains(&String::from("mcp")),
      "{windowed}"
    );
  }

  for verb in ["verify", "validate-configs", "export-shaders"] {
    let options: Vec<String> = names(&find(verb).options);

    assert!(options.contains(&String::from("root")), "{verb}");

    for windowed in [
      "mcp",
      "listen",
      "window-input",
      "draw-hidden",
      "offscreen",
      "preset",
      "set",
      "development",
      "no-development",
    ] {
      assert!(!options.contains(&String::from(windowed)), "{verb} takes no {windowed}");
    }
  }

  // `console` opens no window, yet takes the level's flags and a directory of saves.
  let console: Vec<String> = names(&find("console").options);

  assert_eq!(names(&find("console").arguments), ["file"]);
  assert!(
    ["root", "saves", "development", "no-development"]
      .iter()
      .all(|option| console.contains(&String::from(*option))),
    "{console:?}"
  );
  assert!(!console.contains(&String::from("mcp")) && !console.contains(&String::from("preset")));

  assert_eq!(names(&find("verify").arguments), ["file"]);
  assert_eq!(names(&find("help").options), ["json", "help"]);
  assert!(names(&description.launch.options).contains(&String::from("version")));
}

#[test]
fn describes_the_development_options_as_development_and_every_other_as_every_runs() {
  let description: GameDescription = GameDescriber::describe();
  let mut runs: Vec<(&str, &[GameLaunchOptionDescription])> = vec![("menu", &description.launch.options)];
  let mut development: Vec<String> = Vec::new();

  runs.extend(description.launch.verbs.iter().flat_map(|verb| {
    [
      (verb.name.as_str(), verb.arguments.as_slice()),
      (verb.name.as_str(), verb.options.as_slice()),
    ]
  }));

  for (run, options) in runs {
    for option in options {
      let expected: GameAvailability = match GameDevelopmentOption::of_name(&option.name) {
        Some(_) => GameAvailability::Development,
        None => GameAvailability::Release,
      };

      assert_eq!(option.availability, expected, "{run} {}", option.name);

      if expected == GameAvailability::Development {
        development.push(format!("{run} --{}", option.name));
      }
    }
  }

  assert_eq!(
    development,
    [
      "menu --mode",
      "start --paused",
      "start --mode",
      "load --paused",
      "load --mode",
      "replay --paused"
    ]
  );

  for run in ["start", "load", "replay"] {
    let verb: &GameLaunchVerbDescription = description
      .launch
      .verbs
      .iter()
      .find(|verb| verb.name == run)
      .expect("a windowed verb");

    for level in ["development", "no-development"] {
      assert!(
        verb
          .options
          .iter()
          .any(|option| option.name == level && option.is_flag && option.availability == GameAvailability::Release),
        "{run} --{level}"
      );
    }
  }
}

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
  assert!(
    pose.answer.is_some(),
    "the typed pose it answers beside its lines, its schema presentation's"
  );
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
  assert_eq!(parse(&["xrf-game", "--root", "r"]).verb, None);
  assert!(matches!(
    parse(&["xrf-game", "start", "all"]).verb,
    Some(GameVerbArgument::Start(_))
  ));
}

#[test]
fn the_documentation_site_has_the_description_help_json_prints() {
  let mut written: Vec<u8> = Vec::new();

  GameDescriber::write_help(&mut written, true).expect("the description writes");

  let text: String = String::from_utf8(written).expect("the description is text");

  assert_eq!(
    serde_json::from_str::<GameDescription>(&text).expect("the description reads"),
    GameDescriber::describe()
  );
  SnapshotFile::new(
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/xrf-docs/descriptions/game.json"),
    text,
  )
  .keep();
}
