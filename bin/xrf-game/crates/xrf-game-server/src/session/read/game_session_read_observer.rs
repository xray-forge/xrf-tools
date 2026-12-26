use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// Observer of the stages of a session's read, called from the pool thread that runs each stage. Every stage that
/// begins also finishes, even when its read fails.
pub trait GameSessionReadObserver: Sync {
  /// Reports that `stage` began.
  fn begin(&self, stage: GameSessionReadStage);

  /// Reports that `stage` finished, successfully or not.
  fn finish(&self, stage: GameSessionReadStage);
}
