use crate::wire::game_request::GameRequest;

/// What the endpoint's reader hands the game, in the order it happened: a bridge's request, the attached bridge
/// leaving, or the bridge's input ending for the game it started.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEndpointMessage {
  /// A request, answered by its id to whoever drives the game.
  Request(GameRequest),
  /// The bridge attached left, its connection closed or shut down: nothing it asked is answered any more, and what its
  /// input held down is let go, so the next bridge starts from a game nobody drives.
  Left,
  /// The input of the bridge that started the game ended: the game quits, so a bridge that dies leaves no game holding
  /// its executable.
  Ended,
}
