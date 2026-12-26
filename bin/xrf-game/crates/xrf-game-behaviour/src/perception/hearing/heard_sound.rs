use crate::perception::hearing::listener::Listener;
use crate::perception::stimulus::Stimulus;

/// Sound a creature heard this tick, not yet remembered.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HeardSound<'a> {
  pub(crate) listener: Listener<'a>,
  pub(crate) stimulus: Stimulus,
}
