use crate::line::game_event::GameEvent;
use crate::line::game_response::GameResponse;

/// Game standard output line: an answer or an unsolicited event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLine {
  /// Answer to a request, by id.
  Response(GameResponse),
  /// Unsolicited line.
  Event(GameEvent),
}

impl GameLine {
  /// Parses `line`; `None` for other lines, which the bridge skips.
  pub fn parse(line: &str) -> Option<Self> {
    let line: &str = line.trim();

    // An answer is tried first: all but a game's first line are one, and an event read first holds a whole answer before
    // it finds no event in it.
    serde_json::from_str::<GameResponse>(line)
      .map(Self::Response)
      .or_else(|_| serde_json::from_str::<GameEvent>(line).map(Self::Event))
      .ok()
  }
}
