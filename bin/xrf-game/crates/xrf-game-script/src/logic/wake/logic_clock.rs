/// Clock that a rule or a transition waits by.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogicClock {
  /// Seconds of play, whatever the speed of the game's day.
  Play,
  /// Seconds of the game's day, which runs faster and may jump ahead.
  Game,
}
