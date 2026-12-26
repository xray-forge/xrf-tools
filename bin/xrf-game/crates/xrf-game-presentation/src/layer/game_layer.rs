use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_platform::PlatformEvent;

use crate::layer::game_input_reply::GameInputReply;

/// Presentation layer over a shared context `C`, which is `GameLayerContext` in the game.
///
/// `GameLayers` runs each stage of a frame through its layers; a layer implements the stages it needs.
pub trait GameLayer<C> {
  /// Appends the layer's own input to `events`, stamped `at` on the platform clock. Every layer is offered it as window
  /// input.
  fn feed(&mut self, _at: Duration, _events: &mut Vec<PlatformEvent>) {}

  /// Handles an event the layers above passed on.
  fn take_event(&mut self, _event: &PlatformEvent, _context: &mut C) -> GameInputReply {
    GameInputReply::Unhandled
  }

  /// Releases held input at `at`, after a layer above seized keyboard and mouse.
  fn release_input(&mut self, _at: Duration, _context: &mut C) {}

  /// Returns whether the layer seized or returned keyboard and mouse without an event, as a console line can cause.
  ///
  /// It is called once per frame after the updates, and returns `Unhandled` when nothing changed.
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

  /// Draws the layer over the layers below, after all updates.
  fn draw(&mut self, _context: &mut C) {}

  /// Returns the time of the layer's next work without an event, which ends the main thread's wait, or `None` for none.
  fn get_due(&self) -> Option<Instant> {
    None
  }
}
