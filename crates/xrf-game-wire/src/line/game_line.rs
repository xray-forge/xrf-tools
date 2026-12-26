use crate::line::game_event::GameEvent;
use crate::line::game_response::GameResponse;

/// Line of the game's standard output: an answer or an event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLine {
  /// Answer to a request, matched by its id.
  Response(GameResponse),
  /// Event sent without a request.
  Event(GameEvent),
}

impl GameLine {
  /// Parses `line`; `None` for any other line, which the bridge skips.
  pub fn parse(line: &str) -> Option<Self> {
    let line: &str = line.trim();

    // Every line but the game's first is an answer, so it is tried first; the event parser would buffer a whole answer
    // before failing.
    serde_json::from_str::<GameResponse>(line)
      .map(Self::Response)
      .or_else(|_| serde_json::from_str::<GameEvent>(line).map(Self::Event))
      .ok()
  }
}
