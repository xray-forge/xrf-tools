/// Memoized read of the state `S` that [`crate::GameLoop::subscribe`] keeps fresh: a cheap key naming what the model
/// is built from, and the build. The loop thread finds the key after each published frame, each load and once when the
/// subscription arrives, and builds again only when the key changed or the state was put back from outside, by a load
/// or a round trip. Both take the state shared, so a read can never write it, and a key equal to the last means a model
/// equal to the last.
pub trait LoopModelRead<S>: Send + 'static {
  /// What the read builds, shared with the subscriber across threads.
  type Model: Send + Sync + 'static;
  /// What the model is built from, such as table stamps and row ticks; equal keys build equal models.
  type Key: Eq + Send + 'static;

  /// Returns the key of the state now, cheap beside a build.
  fn find_key(&self, state: &S) -> Self::Key;

  /// Builds the model of the state now.
  fn build(&self, state: &S) -> Self::Model;
}
