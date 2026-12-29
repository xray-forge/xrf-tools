use crate::session::read::game_session_read_observer::GameSessionReadObserver;

/// Stage of a session's opening long enough to show. The AI map has no stage, as it reads beside the start.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum GameSessionReadStage {
  /// Start of the new game: placed objects, A-Life, characters, supplies, and the player and creature configs.
  Start,
  /// Level data, player start and weather.
  Level,
  /// Collision of the level built into its physics world.
  Physics,
}

impl GameSessionReadStage {
  /// Runs `work` as this stage, and reports its begin and finish to `observer`.
  pub(crate) fn run<T>(self, observer: &dyn GameSessionReadObserver, work: impl FnOnce() -> T) -> T {
    observer.begin(self);

    let done: T = work();

    observer.finish(self);

    done
  }
}
