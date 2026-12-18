//! What a run is assembled with by its level: a release run's overlay has the console's half alone, the drawer with no
//! tools mode, and keeps the player's keys (the screenshot, Pause, the quick keys and the takeover chord); a
//! development run's keeps the tools whole. Both hold the tools' console and state, which every part the tools create
//! shares, so where the game stands reads the same in each.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use log::Level;
use xrf_game_command::CommandAvailability;
use xrf_game_console::ConsoleAnswer;
use xrf_game_devtools::DevtoolsKeys;
use xrf_game_overlay::{OverlayHolds, OverlayHost};
use xrf_game_platform::{PlatformEvent, PlatformEventKind};
use xrf_game_presentation::{GameBindingPress, GameOverlay, GameOverlayTools, GameWindowTakeover};
use xrf_game_settings::GameSettings;
use xrf_logging::LogTail;

use crate::game_tools::GameTools;
use crate::overlay::game_console_overlay::GameConsoleOverlay;
use crate::overlay::game_tools_drawer::GameToolsDrawer;
use crate::overlay::game_tools_taken::GameToolsTaken;
use crate::tests::fixtures::{Played, panels, panels_mut};

/// Nothing of the game's holding input.
const NONE: OverlayHolds = OverlayHolds {
  is_drawer: false,
  is_tools: false,
  is_screen: false,
  is_menu: false,
};

/// Creates the overlay's tools half a run at `is_development` is assembled with over `tools`.
fn overlay(tools: &GameTools, is_development: bool) -> Box<dyn GameOverlayTools> {
  tools.create_overlay(Arc::new(LogTail::new(Level::Info, 10)), is_development)
}

/// Creates the tools with tools mode switched on, as a `tools on` line would leave them.
fn in_tools_mode() -> GameTools {
  let tools: GameTools = GameTools::default();

  panels_mut(&tools).set_tools(true);
  tools
}

#[test]
fn assembles_a_release_run_with_the_console_alone_and_a_development_run_with_the_whole() {
  let in_tools_mode: GameTools = in_tools_mode();
  let mut release: Box<dyn GameOverlayTools> = overlay(&in_tools_mode, false);
  let mut development: Box<dyn GameOverlayTools> = overlay(&in_tools_mode, true);

  assert_eq!(
    release.get_setup(),
    GameToolsDrawer::SETUP,
    "the console key left untyped"
  );
  assert_eq!(
    release.hold(NONE),
    NONE,
    "a shut drawer and no tools mode hold input, whatever the panels hold"
  );
  assert!(release.lend().is_some(), "the drawer to build");

  assert_eq!(development.get_setup(), GameToolsDrawer::SETUP);
  assert!(development.hold(NONE).is_tools);
  assert!(development.lend().is_some());
}

/// A release run's console key opens and shuts the drawer, which holds input while open and is mirrored into the
/// tools' state for the status read; the tools key is kept from the game too, asking its refused line.
#[test]
fn opens_a_release_runs_drawer_by_the_console_key() {
  let tools: GameTools = GameTools::default();
  let mut console: GameConsoleOverlay =
    GameConsoleOverlay::new(Arc::new(LogTail::new(Level::Info, 10)), Rc::clone(&tools.state));
  let mut host: OverlayHost = OverlayHost::new(GameToolsDrawer::SETUP);
  let press = |scancode| PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::Key {
      scancode,
      is_down: true,
      is_repeat: false,
    },
  };

  assert_eq!(
    console.take_key(&press(DevtoolsKeys::CONSOLE), &mut host),
    GameToolsTaken::Kept
  );
  assert!(console.hold(NONE).is_drawer);
  assert!(panels(&tools).is_drawer_open());

  assert_eq!(
    console.take_key(&press(DevtoolsKeys::CONSOLE), &mut host),
    GameToolsTaken::Kept
  );
  assert_eq!(console.hold(NONE), NONE);
  assert!(!panels(&tools).is_drawer_open());

  assert_eq!(
    console.take_key(&press(DevtoolsKeys::TOOLS), &mut host),
    GameToolsTaken::ToolsAsked
  );
}

/// The tools' console and their overlay half read one state: a `tools on` line run through the console shows in the
/// overlay's hold. A release run's console holds the tools' commands too, listed and refused as development ones.
#[test]
fn shares_the_tools_state_between_their_console_and_overlay_whatever_the_runs_level() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let development: Box<dyn GameOverlayTools> = overlay(&played.assembly, true);

  assert!(!development.hold(NONE).is_tools);
  assert_eq!(played.run("tools on").lines, ["tools on"]);
  assert!(
    development.hold(NONE).is_tools,
    "the line's change, read by the overlay"
  );

  let mut release: Played = Played {
    is_release: true,
    ..Played::new(GameSettings::default(), Vec::new())
  };

  assert_eq!(
    release.console.find_availability("tools on"),
    Some(CommandAvailability::Development)
  );
  assert_eq!(
    release.run("tools on"),
    ConsoleAnswer::fail("'tools' is a development command; this run started without --development")
  );
}

/// The keys a release run keeps send their lines with the console's half alone: the screenshot of the world alone, as a
/// run that shows no tools mode takes it, the Pause key's `pause` and the quick keys; a development run's screenshot
/// key takes the tools in tools mode.
#[test]
fn sends_the_players_key_lines_in_a_release_run_and_a_tools_shot_in_tools_mode() {
  let in_tools_mode: GameTools = in_tools_mode();
  let is_release_tools: bool = overlay(&in_tools_mode, false).hold(NONE).is_tools;
  let is_development_tools: bool = overlay(&in_tools_mode, true).hold(NONE).is_tools;
  let line = |press: GameBindingPress, is_tools: bool| GameOverlay::create_key_line(press, is_tools);

  assert_eq!(
    line(GameBindingPress::Screenshot, is_release_tools).as_deref(),
    Some("screenshot clean")
  );
  assert_eq!(
    line(GameBindingPress::Screenshot, is_development_tools).as_deref(),
    Some("screenshot tools")
  );
  assert_eq!(
    line(GameBindingPress::Pause, is_release_tools).as_deref(),
    Some("pause")
  );
  assert_eq!(
    line(GameBindingPress::QuickSave, is_release_tools).as_deref(),
    Some("save")
  );
  assert_eq!(
    line(GameBindingPress::QuickLoad, is_release_tools).as_deref(),
    Some("load")
  );
  assert_eq!(
    line(GameBindingPress::Noclip, is_release_tools),
    None,
    "the noclip key's line is the player layer's"
  );
  assert_eq!(GameWindowTakeover::create_line().as_deref(), Some("window_input on"));
}
