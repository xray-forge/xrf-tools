/// Place of a transition among those of every state machine, in the order they are evaluated.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TransitionId(pub(crate) u32);
