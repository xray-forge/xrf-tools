//! Assembled console: help, the marks of a release run, and completion.

use xrf_collections::BTreeSet;
use xrf_game_command::{CommandAvailability, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleChoice, ConsoleReply};
use xrf_game_loop::LoopSession;
use xrf_game_presentation::GameConsoleMusic;
use xrf_game_server::GameServerLine;
use xrf_game_settings::{GamePreset, GameSettings};
use xrf_testing::SnapshotFile;

use crate::tests::fixtures::{Played, screenshot_saved, wait_line};

fn read_help_name(line: &str) -> Option<String> {
  let words: Vec<&str> = line.split_whitespace().collect();
  let count: usize = if line.starts_with(' ') { 2 } else { 1 };

  words.get(..count).map(|name| name.join(" "))
}

#[test]
fn lists_every_systems_commands_in_name_order_whichever_registrar_put_them_in() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let names: Vec<String> = played
    .run("help")
    .lines
    .iter()
    .filter_map(|line| read_help_name(line))
    .collect();

  assert_eq!(
    names,
    [
      "help",
      "action",
      "action add_fact",
      "action apply_effect",
      "action attack",
      "action cancel_event",
      "action clear_effects",
      "action emit_event",
      "action enter_state",
      "action explode",
      "action give_item",
      "action give_loadout",
      "action give_money",
      "action hit",
      "action increment_fact",
      "action knock_down",
      "action launch",
      "action remove_effect",
      "action resurrect",
      "action set_attribute",
      "action set_fact",
      "action set_health",
      "action spawn",
      "action stagger",
      "action start_quest",
      "action start_state_machine",
      "action stop_attack",
      "action stop_patrol",
      "action take_money",
      "action throw",
      "action walk_patrol",
      "alife",
      "alife events",
      "alife status",
      "bind",
      "camera",
      "camera free",
      "camera goto",
      "camera pose",
      "crash",
      "damage",
      "damage events",
      "damage table",
      "draw",
      "effects",
      "effects events",
      "effects status",
      "export_configs",
      "facts",
      "facts list",
      "facts test",
      "find",
      "freeze",
      "handlers",
      "hooks",
      "hud",
      "inspect",
      "inventory",
      "inventory drop",
      "inventory drop_active",
      "inventory move",
      "inventory put",
      "inventory quick_slot",
      "inventory quick_use",
      "inventory slots",
      "inventory take",
      "inventory take_all",
      "inventory use",
      "inventory wield",
      "load",
      "log",
      "log level",
      "logic",
      "logic events",
      "logic quests",
      "logic rule",
      "logic rules",
      "logic state_machine",
      "logic state_machines",
      "logic stats",
      "logic trace",
      "lose_gpu",
      "menu",
      "music",
      "music list",
      "music set",
      "noclip",
      "panel",
      "patrol",
      "patrol list",
      "pause",
      "preload",
      "quit",
      "relations",
      "relations faction",
      "relations object",
      "relations species",
      "rules",
      "rules difficulty",
      "save",
      "saves",
      "saves delete",
      "screenshot",
      "settings",
      "settings list",
      "settings save",
      "start",
      "state_check",
      "status",
      "step",
      "stop",
      "time",
      "time factor",
      "timings",
      "timings frame",
      "timings main",
      "timings tick",
      "tools",
      "travel",
      "view",
      "view debug",
      "weapon",
      "weapon aim",
      "weapon ammo",
      "weapon fire",
      "weapon lower",
      "weapon mode_next",
      "weapon mode_prev",
      "weapon release",
      "weapon reload",
      "weapon switch",
      "weapon zoom_in",
      "weapon zoom_out",
      "weather",
      "weather fx",
      "weather list",
      "weather set",
      "window_input",
      "<variable>"
    ]
  );
}

#[test]
fn takes_every_value_completion_offers_past_a_commands_name() {
  let mut played: Played = Played::running(LoopSession::default());

  played.server.wait_frame();

  // Completion lists the commands by their first letter.
  let names: Vec<String> = ('a'..='z')
    .flat_map(|letter| played.complete(&letter.to_string()).choices)
    .filter(|choice| !choice.is_group())
    .map(|choice| choice.name)
    .collect();
  let mut lines: Vec<String> = Vec::new();

  for name in names {
    let mut pending: Vec<String> = vec![format!("{name} ")];

    while let Some(line) = pending.pop() {
      let choices: Vec<ConsoleChoice> = played.complete(&line).choices;

      if choices.is_empty() {
        // An argument that completion only names still needs its value typed.
        let is_whole: bool = line.trim() != name && !line.ends_with('=');

        lines.extend(is_whole.then_some(line));
      } else {
        pending.extend(choices.into_iter().map(|choice| choice.line));
      }
    }
  }

  // draw's 10 kinds by 2, hud's 3 parts by 2, view debug's 29, panel's 11 by 2, screenshot's 2, 5 switches' 2 each,
  // bind's 31 actions, crash's 4 kinds, travel's and preload's 2 levels each, and the 85 verbs of the action, alife,
  // camera, damage, effects, facts, inventory, log, logic, music, patrol, relations, rules, saves, settings, time,
  // timings, weapon and weather groups, without emit_event and enter_state, whose delay and number still need their
  // values.
  assert_eq!(
    lines.len(),
    20 + 6 + 29 + 22 + 2 + 5 * 2 + 31 + 4 + 2 * 2 + 85,
    "{lines:?}"
  );
  // Those lines would crash the test.
  lines.retain(|line| !line.starts_with("crash "));
  // `timings frame` needs a second of frames.
  played.frame_times.lock().expect("the times").push(&[20.0; 50]);

  for line in lines {
    let mut reply: ConsoleReply = played.ask(&line);

    played.answer_requests(|kind| Ok(screenshot_saved(kind)));

    let answer: ConsoleAnswer = wait_line(&mut reply);

    // A verb runs as offered, or requests an argument that no list completes (a save's name, a cycle, a track, a
    // creature). The music needs a level's sounds, which the tests do not read, the player has nothing in hand to
    // drop and no health, so it is no living creature, and no rule waits for some events.
    let asked: String = format!("{} needs its ", line.trim());

    assert!(
      !answer.is_failed
        || answer.lines[0].starts_with(&asked)
        || answer.lines[0].starts_with("Not taken: no rule or state machine waits for")
        || answer.lines[0].ends_with("is no living creature online")
        || answer.lines[0].ends_with("takes no hits")
        || [
          GameConsoleMusic::NO_LEVEL,
          GameConsoleMusic::NOT_READ,
          "Not taken: nothing is in hand"
        ]
        .contains(&answer.lines[0].as_str()),
      "'{line}' was refused: {:?}",
      answer.lines
    );
  }
}

#[test]
fn helps_with_a_command_by_the_lists_its_words_take_and_with_a_setting_by_what_it_takes() {
  let mut played: Played = Played::new(GamePreset::High.get_settings(), Vec::new());
  let draw: ConsoleAnswer = played.run("help draw");

  assert!(draw.lines[0].starts_with("draw [kind] [on|off] - lists what the view can draw"));
  assert_eq!(
    draw.lines[1..],
    [
      "kind: squads, smarts, switch, graph, volumes, ladders, paths, falls, projectiles, navigation",
      "switch: on, off"
    ]
  );
  assert!(played.run("help view debug").lines[1].starts_with("view: off, albedo,"));

  assert_eq!(
    played.run("help audio.volumes.music").lines[1..],
    ["A level's music tracks.", "a number, held from 0 to 1"]
  );
  assert_eq!(
    played.run("help window.mode").lines[2..],
    [
      "one of:",
      "  windowed - Framed, movable and resizable window at the configured size.",
      "  fullscreen - Borderless window over the whole display in its mode.",
      "The window takes it the next time the game starts"
    ]
  );
  assert!(played.run("help nosuch").is_failed);
}

#[test]
fn lists_every_command_in_a_release_runs_help_marking_the_development_ones_and_runs_none_of_them() {
  let mut development: Played = Played::new(GameSettings::default(), Vec::new());
  let mut release: Played = Played::new(GameSettings::default(), Vec::new());

  release.is_release = true;

  let listed: Vec<String> = development.run("help").lines;
  let marked: Vec<String> = release.run("help").lines;
  let mut count: usize = 0;

  assert_eq!(marked.len(), listed.len(), "every command is listed");

  for (line, shown) in listed.iter().zip(&marked) {
    let name: String = read_help_name(line).expect("a help line names something");
    let expected: String = match development.console.find_availability(&name) {
      Some(CommandAvailability::Development) => {
        count += 1;

        line.replacen(" - ", " (development) - ", 1)
      }
      _ => line.clone(),
    };

    assert_eq!(*shown, expected, "{name}");
  }

  assert!(count > 0, "development commands are marked");
  assert_eq!(
    release.run("help noclip").lines,
    [
      "noclip (development) - switches between walking and flying through everything",
      "'noclip' is a development command; this run started without --development"
    ]
  );
  assert_eq!(
    release.run("help quit").lines,
    development.run("help quit").lines,
    "a release command's help is a development run's"
  );

  // The refusal comes before the line's words are read.
  for (line, name) in [
    ("noclip", "noclip"),
    ("inventory drop 12", "inventory drop"),
    ("inventory drop", "inventory drop"),
    ("step 3", "step"),
  ] {
    assert_eq!(
      release.run(line),
      ConsoleAnswer::fail(format!(
        "'{name}' is a development command; this run started without --development"
      )),
      "{line}"
    );
  }

  let values: CommandValues = CommandValues::read_json(
    &release
      .console
      .find_signature("camera pose")
      .expect("the pose is declared"),
    &serde_json::json!({ "position": [1, 2, 3] }),
  )
  .expect("the pose's values read");
  let ConsoleReply::Now(answer) = release.ask_values("camera pose", &values) else {
    panic!("refused at once");
  };

  assert_eq!(
    answer,
    ConsoleAnswer::fail("'camera pose' is a development command; this run started without --development"),
    "an exposed call is held as its line is"
  );
  assert_eq!(
    release.run("pause"),
    ConsoleAnswer::fail(GameServerLine::NO_GAME),
    "a release command runs, here to say no game runs"
  );

  let mut playing: Played = Played::running(LoopSession::default());

  playing.is_release = true;

  assert_eq!(
    playing.run("noclip"),
    ConsoleAnswer::fail("'noclip' is a development command; this run started without --development"),
    "a game played is held as the menu is"
  );
}

#[test]
fn keeps_help_and_help_of_every_group_command_and_settings_group_it_lists_as_their_snapshot() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let commands: Vec<String> = played
    .run("help")
    .lines
    .iter()
    .filter_map(|line| read_help_name(line))
    .filter(|name| name != "<variable>")
    .collect();
  let groups: BTreeSet<String> = played
    .run("settings list")
    .lines
    .iter()
    .filter_map(|line| line.split_once(" = ").and_then(|(name, _)| name.split_once('.')))
    .map(|(group, _)| String::from(group))
    .collect();
  let mut snapshot: Vec<String> = Vec::new();

  for asked in [String::from("help")]
    .into_iter()
    .chain(commands.iter().chain(&groups).map(|name| format!("help {name}")))
  {
    let answer: ConsoleAnswer = played.run(&asked);

    snapshot.push(format!("> {asked}{}", if answer.is_failed { " (refused)" } else { "" }));
    snapshot.extend(answer.lines);
    snapshot.push(String::new());
  }

  SnapshotFile::new(
    concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/snapshots/console_help.txt"),
    snapshot.join("\n"),
  )
  .keep();
}
