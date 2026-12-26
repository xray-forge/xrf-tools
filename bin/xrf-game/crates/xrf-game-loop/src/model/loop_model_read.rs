/// Memoized read of the state `S`, kept fresh by [`crate::GameLoop::subscribe`].
///
/// The loop thread finds the key when the subscription arrives, after each published frame and after each load. It
/// builds the model again only when the key changed or a load or a round trip replaced the state.
pub trait LoopModelRead<S>: Send + 'static {
  /// Built model, shared with the subscriber across threads.
  type Model: Send + Sync + 'static;
  /// Inputs of the model, such as table stamps and row ticks; equal keys must build equal models.
  type Key: Eq + Send + 'static;

  /// Returns the key of the current state; it must be cheap compared to a build.
  fn find_key(&self, state: &S) -> Self::Key;

  /// Builds the model of the current state.
  fn build(&self, state: &S) -> Self::Model;
}
