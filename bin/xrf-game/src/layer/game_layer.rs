use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_platform::PlatformEvent;

use crate::layer::game_input_reply::GameInputReply;

/// Presentation layer over a shared context `C` (`GameLayerContext` for the game): agent control, developer tools, HUD,
/// menus or player input. `GameLayers` holds them topmost first and runs each frame stage through them; a layer joins
/// the stages it implements.
pub(crate) trait GameLayer<C> {
  /// Appends input the layer plays itself to `events`, stamped `at` on the platform clock, offered to every layer as
  /// window input.
  fn feed(&mut self, _at: Duration, _events: &mut Vec<PlatformEvent>) {}

  /// Takes an event passed by the layers above, returning its reply.
  fn take_event(&mut self, _event: &PlatformEvent, _context: &mut C) -> GameInputReply {
    GameInputReply::Unhandled
  }

  /// Releases held input at `at`, after a layer above seized keyboard and mouse.
  fn release_input(&mut self, _at: Duration, _context: &mut C) {}

  /// Returns whether it took or returned keyboard and mouse without an event, as a console line switching a mode does;
  /// `Unhandled` when unchanged. Asked once per frame after updates.
  fn settle_input(&mut self, _context: &mut C) -> GameInputReply {
    GameInputReply::Unhandled
  }

  /// Updates the layer for a frame, after its events.
  ///
  /// # Errors
  ///
  /// Returns an error when play cannot continue.
  fn update(&mut self, _context: &mut C) -> XrfResult<()> {
    Ok(())
  }

  /// Draws the layer after all updates, over the layers below.
  fn draw(&mut self, _context: &mut C) {}

  /// Returns when the layer next has eventless work, ending the main thread's wait; `None` when it only answers events.
  fn get_due(&self) -> Option<Instant> {
    None
  }
}
