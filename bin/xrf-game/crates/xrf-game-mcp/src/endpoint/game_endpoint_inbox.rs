use std::sync::mpsc::Sender;
use std::task::Waker;

use crate::endpoint::game_endpoint_message::GameEndpointMessage;

/// Delivery target of endpoint messages: the game's channel and the waker that ends its rest, so requests never wait
/// for the game to look.
pub(crate) struct GameEndpointInbox {
  /// Channel the game drains between frames.
  pub sender: Sender<GameEndpointMessage>,
  /// Main thread waker.
  pub waker: Waker,
}

impl GameEndpointInbox {
  /// Delivers `message` and wakes the game, returning whether it still takes messages.
  pub(crate) fn deliver(&self, message: GameEndpointMessage) -> bool {
    let is_taken: bool = self.sender.send(message).is_ok();

    if is_taken {
      self.waker.wake_by_ref();
    }

    is_taken
  }
}
