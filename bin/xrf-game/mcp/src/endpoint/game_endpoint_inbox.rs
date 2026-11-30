use std::sync::mpsc::Sender;
use std::task::Waker;

use crate::endpoint::game_endpoint_message::GameEndpointMessage;

/// Where the endpoint's reader puts each message for the game: the channel the game takes them from, and the waker
/// that ends the game's rest as one arrives, so a request never waits for the game to look.
pub(crate) struct GameEndpointInbox {
  /// The channel the game drains between frames.
  pub sender: Sender<GameEndpointMessage>,
  /// What wakes the game's main thread.
  pub waker: Waker,
}

impl GameEndpointInbox {
  /// Hands `message` to the game and wakes it, answering whether the game still takes messages.
  pub(crate) fn deliver(&self, message: GameEndpointMessage) -> bool {
    let is_taken: bool = self.sender.send(message).is_ok();

    if is_taken {
      self.waker.wake_by_ref();
    }

    is_taken
  }
}
