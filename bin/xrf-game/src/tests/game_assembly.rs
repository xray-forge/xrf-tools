//! What a run is assembled with by its level: a release run's overlay has no tools half and keeps the player's keys
//! (the screenshot, Pause, the quick keys and the takeover chord); a development run's keeps the tools whole. Both
//! start every extension, so where the game stands reads the same in each.

use std::sync::Arc;

use log::Level;
use xrf_game_config::ConfigIssues;
use xrf_game_overlay::{OverlayHolds, OverlaySetup};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_logging::LogTail;

use crate::input::game_action::GameAction;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bindings::GameBindings;
use crate::input::game_controls::GameControls;
use crate::input::game_input_key::GameInputKey;
use crate::input::game_window_takeover::GameWindowTakeover;
use crate::layer::game_extensions::GameExtensions;
use crate::overlay::game_overlay::GameOverlay;
use crate::overlay::game_overlay_tools::GameOverlayTools;
use crate::run::game_tools::GameTools;
use crate::screenshot::game_screenshot_taker::GameScreenshotTaker;
use crate::tests::fixtures::extensions;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::memory::game_memory_watch::GameMemoryWatch;
use crate::tools::overlay::game_tools_drawer::GameToolsDrawer;
use crate::tools::timing::game_main_times::GameMainTimes;

/// Nothing of the game's holding input.
const NONE: OverlayHolds = OverlayHolds {
  is_drawer: false,
  is_tools: false,
  is_screen: false,
  is_menu: false,
};

/// Creates the overlay's tools half a run at `is_development` is assembled with.
fn overlay(is_development: bool) -> Box<dyn GameOverlayTools> {
  GameTools::overlay(Arc::new(LogTail::new(Level::Info, 10)), is_development)
}

/// Creates the extensions with tools mode switched on, as a `tools on` line would leave them.
fn extensions_in_tools_mode() -> GameExtensions {
  let mut extensions: GameExtensions = extensions();

  extensions
    .get_mut::<GamePanels>()
    .expect("the assembly inserts the panels")
    .set_tools(true);
  extensions
}

#[test]
fn assembles_a_release_run_with_no_tools_half_and_a_development_run_with_the_whole() {
  let in_tools_mode: GameExtensions = extensions_in_tools_mode();
  let mut release: Box<dyn GameOverlayTools> = overlay(false);
  let mut development: Box<dyn GameOverlayTools> = overlay(true);

  assert_eq!(
    release.get_setup(),
    OverlaySetup::default(),
    "no console key to leave untyped"
  );
  assert_eq!(
    release.hold(NONE, &in_tools_mode),
    NONE,
    "no drawer and no tools mode hold input, whatever the panels hold"
  );
  assert!(release.lend().is_none(), "no readouts, menu bar or panels to build");

  assert_eq!(development.get_setup(), GameToolsDrawer::SETUP);
  assert!(development.hold(NONE, &in_tools_mode).is_tools);
  assert!(development.lend().is_some());
}

#[test]
fn starts_every_extension_whatever_the_runs_level() {
  let extensions: GameExtensions = extensions();

  assert!(extensions.get::<GamePanels>().is_some());
  assert!(extensions.get::<GameMemoryWatch>().is_some());
  assert!(extensions.get::<GameMainTimes>().is_some());
  assert!(
    extensions.get::<Box<dyn GameScreenshotTaker>>().is_some(),
    "the writer takes every run's shots"
  );
}

/// The keys a release run keeps send their lines with no tools half: the screenshot of the world alone, as a run that
/// shows no tools mode takes it, the Pause key's `pause` and the quick keys; a development run's screenshot key takes
/// the tools in tools mode.
#[test]
fn sends_the_players_key_lines_in_a_release_run_and_a_tools_shot_in_tools_mode() {
  let in_tools_mode: GameExtensions = extensions_in_tools_mode();
  let is_release_tools: bool = overlay(false).hold(NONE, &in_tools_mode).is_tools;
  let is_development_tools: bool = overlay(true).hold(NONE, &in_tools_mode).is_tools;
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

#[test]
fn binds_the_pause_key_as_x_rays_trees_do() {
  let mut issues: ConfigIssues = ConfigIssues::default();
  let pause: GameInputKey = GameInputKey::Key(PlatformScancode::PAUSE);

  assert_eq!(GameControls::default().get_primary(GameAction::Pause), Some(pause));
  assert_eq!(
    GameControls::read("bind pause kPAUSE", &mut issues).get_primary(GameAction::Pause),
    Some(pause)
  );
  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    GameBindings::default().read(&PlatformEvent {
      at: std::time::Duration::ZERO,
      kind: PlatformEventKind::Key {
        scancode: PlatformScancode::PAUSE,
        is_down: true,
        is_repeat: false,
      },
    }),
    Some(GameBindingPress::Pause)
  );
}
