//! Console commands of the tools over the assembled console, and the lines the tools build.

use xrf_game_command::{CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_devtools::{DevtoolsPanelKind, DevtoolsWeatherPanel};
use xrf_game_loop::LoopSession;
use xrf_game_objects::ObjectId;
use xrf_game_presentation::{
  GameCameraFreeArguments, GameCameraFreeCommand, GameConsoleMusic, GameMusicSetCommand, GameScreenshotCommand,
  GameScreenshotKind, GameSettingsSaveCommand, GameWeather, GameWeatherFxArguments, GameWeatherFxCommand,
  GameWeatherNames, GameWeatherSetArguments, GameWeatherSetCommand, GameWindowInputArguments, GameWindowInputCommand,
};
use xrf_game_server::{
  GameObjectReference, GamePauseArguments, GamePauseCommand, GameQuitCommand, GameStepArguments, GameStepCommand,
  GameTimeFactorArguments, GameTimeFactorCommand, GameTimeOfDayArguments, GameTimeOfDayCommand,
};
use xrf_game_settings::GameSettings;
use xrf_game_state::fixtures::difficulty_fixtures::{DIFFICULTIES, with_difficulties};
use xrf_game_state::fixtures::fixture_states::{player_id, state};
use xrf_game_state::{GameCommandKind, GameTimeCommand, GameWorldCommand};

use crate::control::game_control_layer::GameControlLayer;
use crate::devtools::commands::game_inspect_command::GameInspectCommand;
use crate::devtools::commands::game_panel_command::GamePanelCommand;
use crate::devtools::commands::game_tools_command::GameToolsCommand;
use crate::draw::commands::game_draw_command::GameDrawCommand;
use crate::draw::commands::game_view_debug_command::GameViewDebugCommand;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::tests::fixtures::{Played, list_screen_lines, panels, panels_mut, screenshot_saved, wait_line};

#[test]
fn hands_the_bridge_a_states_refusal_as_the_games_by_its_reason() {
  let played: Played = Played::running(LoopSession::default());
  let refused: ConsoleAnswer = wait_line(&mut played.server.send(
    GameCommandKind::World(GameWorldCommand::Time(GameTimeCommand::SetFactor {
      factor: f32::INFINITY,
    })),
    "time factor = inf",
  ));
  let response: serde_json::Value =
    serde_json::to_value(GameControlLayer::describe_console_answer("7", refused)).expect("JSON");
  assert_eq!(response["ok"], false);
  assert_eq!(
    response["error"],
    "Not taken: a time factor of inf is no number of game seconds a second above 0"
  );
}

#[test]
fn lists_opens_and_shuts_the_developer_panels_whether_a_game_runs_or_not() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("panel").lines,
    vec![
      "panel about shut - About",
      "panel alife shut - A-Life",
      "panel audio shut - Audio",
      "panel cache shut - Cache",
      "panel falls shut - Creature falls",
      "panel graphics shut - Graphics",
      "panel inspector shut - Inspector",
      "panel items shut - Items",
      "panel paths shut - Creature paths",
      "panel state_machines shut - State machines",
      "panel weather shut - Weather and time"
    ]
  );
  assert_eq!(played.run("panel graphics").lines, vec!["panel graphics open"]);
  assert!(panels(&played.assembly).is_open(DevtoolsPanelKind::Graphics));
  assert_eq!(
    played.run("panel GRAPHICS").lines,
    vec!["panel graphics shut"],
    "a panel's name in any case, as consoles read a word"
  );
  assert_eq!(played.run("panel graphics on").lines, vec!["panel graphics open"]);
  assert_eq!(played.run("panel graphics on").lines, vec!["panel graphics open"]);
  assert_eq!(played.run("panel graphics off").lines, vec!["panel graphics shut"]);
  assert_eq!(
    played.run("panel frame"),
    ConsoleAnswer::fail(
      "'frame' is no name: one of about, alife, audio, cache, falls, graphics, inspector, items, paths, \
       state_machines, weather"
    )
  );
  assert!(played.run("panel graphics maybe").is_failed);
  assert!(!panels(&played.assembly).is_open(DevtoolsPanelKind::Graphics));

  assert_eq!(played.run("panel alife on").lines, vec!["panel alife open"]);
  assert!(panels(&played.assembly).is_open(DevtoolsPanelKind::Alife));
  assert!(!panels(&played.assembly).is_open(DevtoolsPanelKind::Graphics));

  // The close button shuts it.
  played.run("panel graphics on");
  panels_mut(&played.assembly).close([DevtoolsPanelKind::Graphics]);

  assert_eq!(
    played.run("panel").lines,
    vec![
      "panel about shut - About",
      "panel alife open - A-Life",
      "panel audio shut - Audio",
      "panel cache shut - Cache",
      "panel falls shut - Creature falls",
      "panel graphics shut - Graphics",
      "panel inspector shut - Inspector",
      "panel items shut - Items",
      "panel paths shut - Creature paths",
      "panel state_machines shut - State machines",
      "panel weather shut - Weather and time"
    ]
  );
}

#[test]
fn switches_tools_mode_on_and_off_whether_a_game_runs_or_not() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert!(!panels(&played.assembly).is_tools());
  assert_eq!(played.run("tools").lines, ["tools on"]);
  assert!(panels(&played.assembly).is_tools());
  assert_eq!(played.run("tools ON").lines, ["tools on"]);
  assert_eq!(played.run("tools off").lines, ["tools off"]);
  assert!(!panels(&played.assembly).is_tools());
  assert_eq!(played.run("tools").lines, ["tools on"]);
  assert!(played.run("tools maybe").is_failed);
  assert!(panels(&played.assembly).is_tools(), "a refusal changes nothing");
}

#[test]
fn inspects_an_object_by_its_id_opening_the_inspector_and_says_who_it_is() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("inspect 3"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'")
  );
  assert!(
    !panels(&played.assembly).is_open(DevtoolsPanelKind::Inspector),
    "nothing to inspect"
  );

  let mut played: Played = Played::running(LoopSession::default());

  assert!(played.run("inspect").is_failed);
  assert_eq!(panels(&played.assembly).get_inspected(), None);

  let answer: ConsoleAnswer = wait_line(&mut played.ask("inspect 3"));

  assert_eq!(answer.lines, ["3 stalker_3: stalker"]);
  assert!(panels(&played.assembly).is_open(DevtoolsPanelKind::Inspector));
  assert_eq!(
    panels(&played.assembly).get_inspected(),
    Some(&GameObjectReference::Id(ObjectId::of_index(3)))
  );

  let gone: ConsoleAnswer = wait_line(&mut played.ask("inspect 9999"));

  assert!(gone.is_failed);
  assert_eq!(
    gone.lines,
    ["No object 9999: the registry holds none by that id, or let it go"]
  );

  let unnamed: ConsoleAnswer = wait_line(&mut played.ask("inspect shore.door"));

  assert!(unnamed.is_failed);
  assert_eq!(
    unnamed.lines,
    ["No object 'shore.door': the registry holds none by that placement key or story id, or let it go"]
  );
}

#[test]
fn lists_and_shows_the_debug_views_whether_a_game_runs_or_not_refusing_a_view_not_listed() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let listed: Vec<String> = played.run("view debug").lines;

  assert_eq!(listed.len(), GameDebugView::ALL.len());
  assert!(listed[0].starts_with("off (shown) - the finished frame"));
  assert!(listed[1].starts_with("albedo - each surface's own colour"));
  assert!(
    played.run("view debug ALBEDO").lines[0].starts_with("Showing albedo: "),
    "a view's name in any case, as consoles read a word"
  );
  assert!(played.run("view debug albedo").lines[0].starts_with("Showing albedo: "));
  assert_eq!(panels(&played.assembly).get_debug_view(), GameDebugView::Albedo);
  assert!(played.run("view debug").lines[1].starts_with("albedo (shown) - "));
  assert_eq!(
    played.run("view debug wireframe"),
    ConsoleAnswer::fail(format!(
      "'wireframe' is no view: one of {}",
      GameDebugView::ALL.map(GameDebugView::get_name).join(", ")
    ))
  );
  assert!(played.run("view debug albedo now").is_failed);
  assert_eq!(
    panels(&played.assembly).get_debug_view(),
    GameDebugView::Albedo,
    "a refused line changes nothing"
  );
  assert_eq!(
    played.run("view debug off").lines,
    ["Debug view off: the finished frame, every pass applied"],
    "the normal picture answers as the view going back to it"
  );
  assert_eq!(panels(&played.assembly).get_debug_view(), GameDebugView::Final);
}

#[test]
fn has_the_view_lose_its_gpu_at_each_line() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(panels(&played.assembly).count_gpu_losses(), 0);
  assert!(!played.run("lose_gpu").is_failed);
  assert_eq!(panels(&played.assembly).count_gpu_losses(), 1);
}

#[test]
fn lists_and_switches_the_drawings_whether_a_game_runs_or_not_refusing_a_kind_not_listed() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let listed: Vec<String> = played.run("draw").lines;

  assert_eq!(listed.len(), GameDrawKind::ALL.len());
  assert!(listed[0].starts_with("draw squads off - a magenta point at each squad"));
  assert!(
    listed.iter().all(|line| line.contains(" off - ")),
    "nothing drawn at start"
  );
  assert_eq!(played.run("draw squads").lines, ["draw squads on"]);
  assert_eq!(
    played.run("draw SQUADS").lines,
    ["draw squads off"],
    "a kind's name in any case, as consoles read a word"
  );
  assert_eq!(played.run("draw smarts on").lines, ["draw smarts on"]);
  assert_eq!(played.run("draw smarts on").lines, ["draw smarts on"]);
  assert_eq!(played.run("draw graph off").lines, ["draw graph off"]);
  assert_eq!(
    panels(&played.assembly)
      .get_drawn()
      .iter()
      .copied()
      .collect::<Vec<GameDrawKind>>(),
    [GameDrawKind::Smarts]
  );
  assert!(played.run("draw").lines[1].starts_with("draw smarts on - "));
  assert_eq!(
    played.run("draw labels"),
    ConsoleAnswer::fail(
      "'labels' is no kind: one of squads, smarts, switch, graph, volumes, ladders, paths, falls, projectiles, \
       navigation"
    )
  );
  assert_eq!(
    played.run("draw smarts maybe"),
    ConsoleAnswer::fail("'maybe' is neither on nor off")
  );
  assert!(played.run("draw smarts off now").is_failed);
  assert_eq!(
    panels(&played.assembly)
      .get_drawn()
      .iter()
      .copied()
      .collect::<Vec<GameDrawKind>>(),
    [GameDrawKind::Smarts],
    "a refused line changes nothing"
  );
}

#[test]
fn takes_every_line_the_tools_keys_and_panels_build_none_refused_for_how_it_is_written() {
  let mut played: Played = Played::over(with_difficulties(state(), DIFFICULTIES));

  played.weather = GameWeather::new(GameWeatherNames {
    offered: vec![String::from("w_clear1")],
    start: Some(String::from("w_clear1")),
    cycles: vec![String::from("w_clear1")],
    effects: vec![String::from("fx_surge_day_3")],
  });
  played.server.wait_frame();
  // Load last save reads the newest save.
  played.write_save("last light");

  let switches: [Option<bool>; 3] = [Some(true), Some(false), None];
  let mut lines: Vec<String> = switches
    .into_iter()
    .map(|switch| GamePauseCommand::create_line(&GamePauseArguments { switch }))
    .chain(
      DevtoolsWeatherPanel::STEPS.map(|ticks| GameStepCommand::create_line(&GameStepArguments { ticks: Some(ticks) })),
    )
    .map(|line| line.expect("a pace line in its bounds"))
    .chain(list_screen_lines())
    .chain(
      [
        GameSettingsSaveCommand::create_line(&CommandNoArguments {}),
        GameQuitCommand::create_line(&CommandNoArguments {}),
      ]
      .map(|line| line.expect("a settings or quit line in its bounds")),
    )
    .collect();

  for is_on in [true, false] {
    lines.extend(
      DevtoolsPanelKind::ALL
        .map(|kind| GamePanelCommand::create_switch_line(kind, is_on).expect("a panel line in its bounds")),
    );
    lines.extend(
      GameDrawKind::ALL
        .map(|kind| GameDrawCommand::create_switch_line(kind, is_on).expect("a draw line in its bounds")),
    );
    lines.extend(
      [
        GameToolsCommand::create_switch_line(is_on),
        GameCameraFreeCommand::create_line(&GameCameraFreeArguments { switch: Some(is_on) }),
        GameWindowInputCommand::create_line(&GameWindowInputArguments { switch: Some(!is_on) }),
        GameWeatherSetCommand::create_line(&GameWeatherSetArguments {
          cycle: String::from("w_clear1"),
          cut: is_on,
        }),
      ]
      .map(|line| line.expect("a tools, camera, window input or weather line in its bounds")),
    );
  }

  lines.extend(
    GameDebugView::ALL.map(|view| GameViewDebugCommand::create_view_line(view).expect("a view line in its bounds")),
  );
  lines.extend(
    GameScreenshotKind::ALL
      .map(|kind| GameScreenshotCommand::create_kind_line(kind).expect("a screenshot line in its bounds")),
  );
  lines.extend([
    GameInspectCommand::create_object_line(player_id()).expect("an inspect line in its bounds"),
    GameWeatherFxCommand::create_line(&GameWeatherFxArguments {
      effect: Some(String::from("fx_surge_day_3")),
    })
    .expect("an effect line in its bounds"),
    GameWeatherFxCommand::create_line(&GameWeatherFxArguments { effect: None }).expect("a stop line in its bounds"),
    GameTimeOfDayCommand::create_line(&GameTimeOfDayArguments {
      time: Some(String::from("09:00")),
    })
    .expect("a time line in its bounds"),
    GameTimeFactorCommand::create_line(&GameTimeFactorArguments { factor: Some(10.0) })
      .expect("a factor line in its bounds"),
    GameMusicSetCommand::create_track_line(Some("shore_2")).expect("a track line in its bounds"),
    GameMusicSetCommand::create_track_line(None).expect("an auto line in its bounds"),
  ]);

  // The tests load no level sounds, so the music lines are refused for that reason alone.
  let unread: [&str; 2] = [GameConsoleMusic::NO_LEVEL, GameConsoleMusic::NOT_READ];

  for line in lines {
    let mut reply: ConsoleReply = played.ask(&line);

    // A screenshot or save answers once the writer is done, and a load once the save is applied.
    played.answer_requests(|kind| Ok(screenshot_saved(kind)));

    let answer: ConsoleAnswer = played.wait_line(&mut reply);

    assert!(
      !answer.is_failed || unread.contains(&answer.lines[0].as_str()),
      "'{line}' was refused: {:?}",
      answer.lines
    );
  }
}
