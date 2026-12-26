/// Input of a load, which is queued only once every input settled, with a value or without.
pub trait LoadPrerequisite: Send + Sync {
  /// Runs `continuation` at once when settled, else later on the thread that settles the load.
  ///
  /// A continuation runs inside the settling load, so it may only queue or count, never read or wait.
  fn when_settled(&self, continuation: Box<dyn FnOnce() + Send>);
}
