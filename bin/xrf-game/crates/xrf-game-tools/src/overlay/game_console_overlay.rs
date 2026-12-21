use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use xrf_game_devtools::{DevtoolsBuild, DevtoolsLayer};
use xrf_game_overlay::{OverlayContent, OverlayHold, OverlayHolds, OverlayHost, OverlaySetup};
use xrf_game_platform::PlatformEvent;
use xrf_game_presentation::{GameConsoleShown, GameOverlayBuilt, GameOverlayLent, GameOverlayTools};
use xrf_logging::LogTail;

use crate::devtools::commands::game_tools_command::GameToolsCommand;
use crate::game_tools_state::GameToolsState;
use crate::overlay::game_tools_content::GameToolsContent;
use crate::overlay::game_tools_drawer::GameToolsDrawer;
use crate::overlay::game_tools_taken::GameToolsTaken;

/// The console's half of the game's overlay, every run's: the drawer and the tools' keys (`GameToolsDrawer`), the lines
/// typed into it and the log it shows. A release run is lent it alone, so its console opens and runs every line, the
/// development ones refused by the console's gate as from the menu or the bridge, and it knows no tools mode; a
/// development run's `GameToolsOverlay` adds tools mode, the readouts, panels, menu bar and drawing over it.
pub(crate) struct GameConsoleOverlay {
  /// The tools' state, shared with their console, which the drawer is mirrored into.
  state: Rc<RefCell<GameToolsState>>,
  drawer: GameToolsDrawer,
  /// Log records the drawer shows.
  log: Arc<LogTail>,
}

impl GameConsoleOverlay {
  /// Creates the console's half over the tools' `state` with the drawer shut, showing `log`.
  pub(crate) fn new(log: Arc<LogTail>, state: Rc<RefCell<GameToolsState>>) -> Self {
    Self {
      state,
      drawer: GameToolsDrawer::default(),
      log,
    }
  }

  /// Reads the tools' keys from `event` (`GameToolsDrawer::take_key`), mirroring the drawer for whoever reads where the
  /// game stands when the event was one of them.
  pub(crate) fn take_key(&mut self, event: &PlatformEvent, host: &mut OverlayHost) -> GameToolsTaken {
    let taken: GameToolsTaken = self.drawer.take_key(event, host);

    if taken != GameToolsTaken::Passed {
      self.mirror_drawer();
    }

    taken
  }

  /// Lends the drawer to a build with no readouts, panels or menu bar, for the build to add what it shows.
  pub(crate) fn lend_drawer(&mut self) -> DevtoolsBuild<'_> {
    self.drawer.lend()
  }

  /// Returns the drawer's console and panels' windows.
  pub(crate) fn get_layer_mut(&mut self) -> &mut DevtoolsLayer {
    self.drawer.get_layer_mut()
  }

  /// Mirrors the drawer into the open panels, for whoever reads where the game stands.
  fn mirror_drawer(&self) {
    self.state.borrow_mut().panels.set_drawer_open(self.drawer.is_open());
  }
}

impl GameOverlayTools for GameConsoleOverlay {
  fn get_setup(&self) -> OverlaySetup {
    GameToolsDrawer::SETUP
  }

  fn hold(&self, holds: OverlayHolds) -> OverlayHolds {
    self.drawer.hold(holds)
  }

  /// Takes the console and tools keys always. With no tools mode here, the tools key runs `tools on`, which a release
  /// run refuses with a toast saying why.
  fn take_event(&mut self, event: &PlatformEvent, lent: GameOverlayLent<'_, '_>) -> bool {
    let GameOverlayLent { host, context } = lent;

    match self.take_key(event, host) {
      GameToolsTaken::Passed => false,
      GameToolsTaken::Kept => true,
      GameToolsTaken::ToolsAsked => {
        GameToolsCommand::run_switch_line(context, true);

        true
      }
    }
  }

  /// Goes one step back in the drawer, the one hold here: its suggestions hidden, else the drawer shut.
  fn close(&mut self, hold: OverlayHold, lent: GameOverlayLent<'_, '_>) {
    if hold == OverlayHold::Drawer {
      self.drawer.step_back(lent.host);
      self.mirror_drawer();
    }
  }

  fn show_lines(&mut self, shown: Vec<GameConsoleShown>) -> bool {
    self.drawer.show(shown, &self.log)
  }

  /// Lends the drawer alone.
  fn lend(&mut self) -> Option<Box<dyn OverlayContent + '_>> {
    Some(Box::new(GameToolsContent {
      devtools: self.lend_drawer(),
    }))
  }

  /// Runs the lines entered into the drawer and copies its shown rows for a copy with nothing selected.
  fn finish(&mut self, lent: GameOverlayLent<'_, '_>, built: GameOverlayBuilt) -> bool {
    let GameOverlayLent { context, .. } = lent;
    let is_changed: bool = self.drawer.take_lines(context);

    if built.is_copy_unselected
      && let Some(text) = self.drawer.format_shown()
    {
      context.window.get_clipboard_mut().write(&text);
    }

    is_changed
  }
}
