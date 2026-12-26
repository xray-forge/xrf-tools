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

/// Console half of the game's overlay: the drawer with its log and lines, and the tools' keys.
///
/// It is a release run's whole tools half, without tools mode; the console's gate refuses development lines.
/// `GameToolsOverlay` adds the rest in a development run.
pub(crate) struct GameConsoleOverlay {
  /// Tools' state, into which the drawer's open state is copied.
  state: Rc<RefCell<GameToolsState>>,
  drawer: GameToolsDrawer,
  /// Log records the drawer shows.
  log: Arc<LogTail>,
}

impl GameConsoleOverlay {
  /// Creates the console half over the tools' `state`, with the drawer shut and showing `log`.
  pub(crate) fn new(log: Arc<LogTail>, state: Rc<RefCell<GameToolsState>>) -> Self {
    Self {
      state,
      drawer: GameToolsDrawer::default(),
      log,
    }
  }

  /// Handles `event` when it is one of the tools' keys (`GameToolsDrawer::take_key`) and copies the drawer's open
  /// state.
  pub(crate) fn take_key(&mut self, event: &PlatformEvent, host: &mut OverlayHost) -> GameToolsTaken {
    let taken: GameToolsTaken = self.drawer.take_key(event, host);

    if taken != GameToolsTaken::Passed {
      self.mirror_drawer();
    }

    taken
  }

  /// Returns a build with the drawer alone, to which the caller adds readouts, panels and the menu bar.
  pub(crate) fn lend_drawer(&mut self) -> DevtoolsBuild<'_> {
    self.drawer.lend()
  }

  /// Returns the layer of the drawer's console and the panels' windows.
  pub(crate) fn get_layer_mut(&mut self) -> &mut DevtoolsLayer {
    self.drawer.get_layer_mut()
  }

  /// Copies the drawer's open state into the tools' state, for the status read.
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

  /// Handles the console and tools keys.
  ///
  /// This half has no tools mode, so the tools key runs `tools on`, which a release run refuses with the reason as a
  /// toast.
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

  /// Steps back in the drawer: hides its suggestions first, then shuts it.
  fn close(&mut self, hold: OverlayHold, lent: GameOverlayLent<'_, '_>) {
    if hold == OverlayHold::Drawer {
      self.drawer.step_back(lent.host);
      self.mirror_drawer();
    }
  }

  fn show_lines(&mut self, shown: Vec<GameConsoleShown>) -> bool {
    self.drawer.show(shown, &self.log)
  }

  /// Returns the drawer alone as the build's content.
  fn lend(&mut self) -> Option<Box<dyn OverlayContent + '_>> {
    Some(Box::new(GameToolsContent {
      devtools: self.lend_drawer(),
    }))
  }

  /// Runs the lines entered into the drawer, and copies its shown rows for a copy with nothing selected.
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
