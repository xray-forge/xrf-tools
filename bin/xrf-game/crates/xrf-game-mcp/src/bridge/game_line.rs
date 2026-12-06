use crate::wire::game_event::GameEvent;
use crate::wire::game_response::GameResponse;

/// Game standard output line: an answer or an unsolicited event.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GameLine {
  /// Answer to a request, by id.
  Response(GameResponse),
  /// Unsolicited line.
  Event(GameEvent),
}

impl GameLine {
  /// Parses `line`; `None` for other lines, which the bridge skips.
  pub(crate) fn parse(line: &str) -> Option<Self> {
    let line: &str = line.trim();

    serde_json::from_str::<GameEvent>(line)
      .map(Self::Event)
      .or_else(|_| serde_json::from_str::<GameResponse>(line).map(Self::Response))
      .ok()
  }
}
