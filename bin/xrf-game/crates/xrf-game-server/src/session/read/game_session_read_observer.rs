use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// Told of each stage of a session's read as it begins and finishes, from the pool thread running it, so a loading view
/// shows the read's progress. Every stage begun is finished, whether its read succeeded or failed.
pub trait GameSessionReadObserver: Sync {
  /// Tells that `stage` began.
  fn begin(&self, stage: GameSessionReadStage);

  /// Tells that `stage` finished, succeeded or failed.
  fn finish(&self, stage: GameSessionReadStage);
}
