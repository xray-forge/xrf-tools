use std::sync::Arc;

/// What another system has a creature play in place of the cycle its speed gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MotionLead {
  /// Holds the pose it is in, as its body falls limp and keeps only its hands and face from the motion.
  Hold,
  /// Stands, however its record moves.
  Stand,
  /// Plays the motion of a name, which moves its whole body, from its start.
  Stagger(Arc<str>),
}
