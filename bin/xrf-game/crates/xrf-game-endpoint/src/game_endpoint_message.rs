use xrf_game_wire::{GameRequest, GameResponse};

/// Endpoint message for the game, in order: a request, the refusal of a line that is none, the attached bridge
/// leaving, or the starting bridge's input ending.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEndpointMessage {
  /// Request, answered by id to the current driver.
  Request(GameRequest),
  /// Answer to a line with an id that is no request this game reads (`GameRequest::read`), answered as it stands, so
  /// a bridge built apart from the game hears so at once rather than waiting out its answer.
  Unreadable(GameResponse),
  /// Attached bridge left: its pending requests go unanswered and its held input is released, so the next bridge finds
  /// an undriven game.
  Left,
  /// Starting bridge's input ended: the game quits, so a dead bridge never leaves a game holding its executable.
  Ended,
}
