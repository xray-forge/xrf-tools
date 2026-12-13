/// What a live load did: whether it replaced the state, and its answer, sent once the loop took over from it, so the
/// asker hears of a load whose frame is published and whose observer saw it.
pub(crate) struct LoopLoaded {
  pub(crate) is_restored: bool,
  pub(crate) answer: Box<dyn FnOnce() + Send>,
}
