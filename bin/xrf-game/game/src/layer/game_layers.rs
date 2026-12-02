use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_platform::PlatformEvent;

use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_layer::GameLayer;

/// Presentation layer chain over context `C`, topmost first. Events go down until a layer keeps one, updates run
/// top-down and drawing bottom-up; adding a layer is a type and a `push`. The chain tracks which layers hold keyboard
/// and mouse, so redundant seizes or yields change nothing.
pub(crate) struct GameLayers<C> {
  entries: Vec<GameLayerEntry<C>>,
}

/// Chain layer and whether it holds keyboard and mouse.
struct GameLayerEntry<C> {
  layer: Box<dyn GameLayer<C>>,
  is_holding: bool,
}

impl<C> Default for GameLayers<C> {
  fn default() -> Self {
    Self { entries: Vec::new() }
  }
}

impl<C> GameLayers<C> {
  /// Adds `layer` below the existing ones.
  pub(crate) fn push(&mut self, layer: impl GameLayer<C> + 'static) {
    self.entries.push(GameLayerEntry {
      layer: Box::new(layer),
      is_holding: false,
    });
  }

  /// Returns whether a layer holds keyboard and mouse, freeing the cursor instead of turning the view.
  pub(crate) fn is_seized(&self) -> bool {
    self.entries.iter().any(|entry| entry.is_holding)
  }

  /// Appends the layers' own input to `events`, stamped `at`.
  pub(crate) fn feed(&mut self, at: Duration, events: &mut Vec<PlatformEvent>) {
    for entry in &mut self.entries {
      entry.layer.feed(at, events);
    }
  }

  /// Offers `event` from the top until a layer keeps it, returning whether one did. A real seize makes the layers below
  /// release held input.
  pub(crate) fn take_event(&mut self, event: &PlatformEvent, context: &mut C) -> bool {
    for index in 0..self.entries.len() {
      let reply: GameInputReply = self.entries[index].layer.take_event(event, context);

      if reply == GameInputReply::Unhandled {
        continue;
      }

      self.hold(index, reply, event.at, context);

      return true;
    }

    false
  }

  /// Makes every layer release held input at `at`, since window input stopped and its releases will never arrive. Input
  /// ownership is unchanged.
  pub(crate) fn release_input(&mut self, at: Duration, context: &mut C) {
    for entry in &mut self.entries {
      entry.layer.release_input(at, context);
    }
  }

  /// Asks each layer from the top whether it took or returned input without an event at `at`, releasing the layers
  /// below a seize as `take_event` does.
  pub(crate) fn settle_input(&mut self, at: Duration, context: &mut C) {
    for index in 0..self.entries.len() {
      let reply: GameInputReply = self.entries[index].layer.settle_input(context);

      self.hold(index, reply, at, context);
    }
  }

  /// Records layer `index`'s input `reply`; a real capture makes the layers below release.
  fn hold(&mut self, index: usize, reply: GameInputReply, at: Duration, context: &mut C) {
    match reply {
      GameInputReply::Unhandled | GameInputReply::Handled => {}
      GameInputReply::Captured => {
        if !std::mem::replace(&mut self.entries[index].is_holding, true) {
          for under in &mut self.entries[index + 1..] {
            under.layer.release_input(at, context);
          }
        }
      }
      GameInputReply::Released => self.entries[index].is_holding = false,
    }
  }

  /// Updates every layer from the top.
  ///
  /// # Errors
  ///
  /// Returns the first layer error; layers below it are not updated.
  pub(crate) fn update(&mut self, context: &mut C) -> XrfResult<()> {
    self
      .entries
      .iter_mut()
      .try_for_each(|entry| entry.layer.update(context))
  }

  /// Draws every layer from the bottom.
  pub(crate) fn draw(&mut self, context: &mut C) {
    for entry in self.entries.iter_mut().rev() {
      entry.layer.draw(context);
    }
  }

  /// Returns the earliest eventless work time among layers.
  pub(crate) fn get_due(&self) -> Option<Instant> {
    self.entries.iter().filter_map(|entry| entry.layer.get_due()).min()
  }
}
