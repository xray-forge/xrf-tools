use crate::wire::game_request::GameRequest;

/// Endpoint message for the game, in order: a request, the attached bridge leaving, or the starting bridge's input
/// ending.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEndpointMessage {
  /// Request, answered by id to the current driver.
  Request(GameRequest),
  /// Attached bridge left: its pending requests go unanswered and its held input is released, so the next bridge finds
  /// an undriven game.
  Left,
  /// Starting bridge's input ended: the game quits, so a dead bridge never leaves a game holding its executable.
  Ended,
}
