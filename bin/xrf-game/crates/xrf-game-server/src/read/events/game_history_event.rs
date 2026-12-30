/// Event held by a history, with the tick of the step that told it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameHistoryEvent<E> {
  pub(crate) tick: u64,
  pub(crate) event: E,
}
