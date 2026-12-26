use xrf_game_wire::{GameRequest, GameResponse};

/// Endpoint message for the game, delivered in order.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEndpointMessage {
  /// Request, answered by id to the current driver.
  Request(GameRequest),
  /// Refusal of a line that has an id but is no request this game reads (`GameRequest::read`), for the game to answer
  /// as it is. A bridge of another build then gets it at once instead of a timeout.
  Unreadable(GameResponse),
  /// Attached bridge left: its pending requests go unanswered and its held input is released, so the next bridge finds
  /// an undriven game.
  Left,
  /// Starting bridge's input ended: the game quits, so a dead bridge never leaves a game holding its executable.
  Ended,
}
