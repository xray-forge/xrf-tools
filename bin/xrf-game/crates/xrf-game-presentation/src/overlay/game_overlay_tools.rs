use std::time::Instant;

use xrf_game_overlay::{OverlayContent, OverlayHold, OverlayHolds, OverlaySetup};
use xrf_game_platform::PlatformEvent;

use crate::catalog::game_item_icons::GameItemIcons;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::overlay::game_overlay_built::GameOverlayBuilt;
use crate::overlay::game_overlay_lent::GameOverlayLent;

/// Hooks of the developer tools into the game's overlay.
///
/// The overlay calls them for input, for each draw and for each build. Every hook does nothing by default, so `()` is
/// an overlay without tools.
pub trait GameOverlayTools {
  /// Returns the one-time setup of the host: the passes a build may take and the characters never typed.
  fn get_setup(&self) -> OverlaySetup {
    OverlaySetup::default()
  }

  /// Returns `holds` with the tools' own added: the drawer and tools mode.
  fn hold(&self, holds: OverlayHolds) -> OverlayHolds {
    holds
  }

  /// Takes `event` before the game reads its bindings, returning whether the tools kept it.
  fn take_event(&mut self, _event: &PlatformEvent, _lent: GameOverlayLent<'_, '_>) -> bool {
    false
  }

  /// Closes `hold`, one of the tools' own, after Escape was pressed while it was in front.
  fn close(&mut self, _hold: OverlayHold, _lent: GameOverlayLent<'_, '_>) {}

  /// Shows the lines answered since the last draw and any other news for the tools, returning whether anything changed.
  fn show_lines(&mut self, _shown: Vec<GameConsoleShown>) -> bool {
    false
  }

  /// Prepares the tools' content of the build at `now`, before the game's is filled.
  ///
  /// `item_icons` holds the pictures for panels that show items.
  fn prepare(&mut self, _lent: GameOverlayLent<'_, '_>, _item_icons: &GameItemIcons, _now: Instant) {}

  /// Returns the content the tools prepared for the top, corner and panel stages, or `None` for none.
  fn lend(&mut self) -> Option<Box<dyn OverlayContent + '_>> {
    None
  }

  /// Runs the requests made in the tools during the build, after the game's own, returning whether anything changed.
  fn finish(&mut self, _lent: GameOverlayLent<'_, '_>, _built: GameOverlayBuilt) -> bool {
    false
  }
}

/// Overlay without tools.
impl GameOverlayTools for () {}
