/// A load others take as an input: they are queued only once it settled, read or not, so none waits for it inside the
/// pool (`RenderWorkers::launch`).
pub trait LoadPrerequisite: Send + Sync {
  /// Runs `continuation` once the load settled: at once where it has, else on the thread that settles it. A
  /// continuation only queues or counts, never reads or waits, as it runs inside the load that settles.
  fn when_settled(&self, continuation: Box<dyn FnOnce() + Send>);
}
