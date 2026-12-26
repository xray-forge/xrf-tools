/// Result of a live load: whether it replaced the state, and the reply.
///
/// The loop sends the reply after publishing the loaded frame and notifying the observer.
pub(crate) struct LoopLoaded {
  pub(crate) is_restored: bool,
  pub(crate) answer: Box<dyn FnOnce() + Send>,
}
