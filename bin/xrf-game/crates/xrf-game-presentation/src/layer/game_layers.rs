use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_platform::PlatformEvent;

use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_layer::GameLayer;

/// Chain of presentation layers over context `C`, topmost first.
///
/// Events go down until a layer keeps one, updates run from the top and drawing from the bottom. The chain tracks which
/// layers hold keyboard and mouse, so repeated seizes and returns change nothing.
pub struct GameLayers<C> {
  entries: Vec<GameLayerEntry<C>>,
}

/// Layer of the chain, with whether it holds keyboard and mouse.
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
  pub fn push(&mut self, layer: impl GameLayer<C> + 'static) {
    self.entries.push(GameLayerEntry {
      layer: Box::new(layer),
      is_holding: false,
    });
  }

  /// Returns whether a layer holds keyboard and mouse, which frees the cursor.
  pub(crate) fn is_seized(&self) -> bool {
    self.entries.iter().any(|entry| entry.is_holding)
  }

  /// Appends the layers' own input to `events`, stamped `at`.
  pub(crate) fn feed(&mut self, at: Duration, events: &mut Vec<PlatformEvent>) {
    for entry in &mut self.entries {
      entry.layer.feed(at, events);
    }
  }

  /// Offers `event` from the top until a layer keeps it, returning whether one did.
  ///
  /// When a layer newly seizes the input, the layers below release what they hold.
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

  /// Makes every layer release held input at `at`, since window input was turned off. The holders stay the same.
  pub(crate) fn release_input(&mut self, at: Duration, context: &mut C) {
    for entry in &mut self.entries {
      entry.layer.release_input(at, context);
    }
  }

  /// Applies input seized or returned without an event, at `at`, from the top.
  ///
  /// The layers below a new seize release what they hold.
  pub(crate) fn settle_input(&mut self, at: Duration, context: &mut C) {
    for index in 0..self.entries.len() {
      let reply: GameInputReply = self.entries[index].layer.settle_input(context);

      self.hold(index, reply, at, context);
    }
  }

  /// Applies the input `reply` of layer `index`; a new seize makes the layers below release what they hold.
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
  /// Returns the first layer's error; the layers below it are not updated.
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

  /// Returns the earliest time a layer has work without an event.
  pub(crate) fn get_due(&self) -> Option<Instant> {
    self.entries.iter().filter_map(|entry| entry.layer.get_due()).min()
  }
}
