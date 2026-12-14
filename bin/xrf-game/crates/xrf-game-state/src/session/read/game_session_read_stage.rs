use crate::session::read::game_session_read_observer::GameSessionReadObserver;

/// A stage of a session's opening that takes long enough to show: the new game's start and the level's physics, which
/// the simulation's read reads, and the level, which the opening reads beside it. The level's AI map reads well inside
/// the physics' time, so it is no stage of its own.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum GameSessionReadStage {
  /// The new game's start: spawn objects, A-Life, characters and supplies, and the player and creature configs.
  Start,
  /// The level read as `xrf-level-source` reads it: its world data, player start and weather.
  Level,
  /// The level's collision built into its physics world.
  Physics,
}

impl GameSessionReadStage {
  /// Runs `work` as this stage, telling `observer` it began and then that it finished, whatever `work` returns.
  pub(crate) fn run<T>(self, observer: &dyn GameSessionReadObserver, work: impl FnOnce() -> T) -> T {
    observer.begin(self);

    let done: T = work();

    observer.finish(self);

    done
  }
}
