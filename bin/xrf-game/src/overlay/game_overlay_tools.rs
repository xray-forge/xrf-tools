use std::time::Instant;

use xrf_game_overlay::{OverlayContent, OverlayHold, OverlayHolds, OverlaySetup};
use xrf_game_platform::PlatformEvent;

use crate::catalog::game_item_icons::GameItemIcons;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::layer::game_extensions::GameExtensions;
use crate::overlay::game_overlay_built::GameOverlayBuilt;
use crate::overlay::game_overlay_lent::GameOverlayLent;

/// The developer tools as the game's overlay sees them, naming no tool: hooks the overlay calls in its three phases,
/// each lent what the phase holds. Input: the tools' holds, their keys before any binding, and Escape closing a hold of
/// theirs. Each draw: the lines answered since the last. Each build: preparing what they show, lending it to the host's
/// top, corner and panel stages, and following what the build asked. Every hook does nothing by default, so `()` is
/// the overlay with no tools: no drawer, no tools mode, no readouts, panels or menu bar, the player's half alone.
pub(crate) trait GameOverlayTools {
  /// Returns how the host is set up once: the passes a build may take and the characters never typed.
  fn get_setup(&self) -> OverlaySetup {
    OverlaySetup::default()
  }

  /// Returns `holds`, the game's, with the tools' own as they stand: the drawer, and tools mode as `extensions` hold
  /// it.
  fn hold(&self, holds: OverlayHolds, _extensions: &GameExtensions) -> OverlayHolds {
    holds
  }

  /// Takes `event` before the game reads its bindings, whatever holds, returning whether the tools kept it from the
  /// game.
  fn take_event(&mut self, _event: &PlatformEvent, _lent: GameOverlayLent<'_, '_>) -> bool {
    false
  }

  /// Closes `hold`, one of the tools' own, which Escape asked closed while it stood in front.
  fn close(&mut self, _hold: OverlayHold, _lent: GameOverlayLent<'_, '_>) {}

  /// Shows `shown`, the lines answered since the last draw, with what else came in for the tools since, returning
  /// whether anything new shows.
  fn show_lines(&mut self, _shown: Vec<GameConsoleShown>) -> bool {
    false
  }

  /// Prepares the build at `now` from `lent`: what the tools show, filled before the game's half is, `item_icons`
  /// lent to what shows items.
  fn prepare(&mut self, _lent: GameOverlayLent<'_, '_>, _item_icons: &GameItemIcons, _now: Instant) {}

  /// Lends the build what the tools prepared, shown in the host's top, corner and panel stages; `None` for nothing.
  fn lend(&mut self) -> Option<Box<dyn OverlayContent + '_>> {
    None
  }

  /// Follows the build `built` from `lent`, after the game's half did: runs what the tools were asked in it,
  /// returning whether anything new shows.
  fn finish(&mut self, _lent: GameOverlayLent<'_, '_>, _built: GameOverlayBuilt) -> bool {
    false
  }
}

/// The overlay assembled with no tools: every hook its default.
impl GameOverlayTools for () {}
