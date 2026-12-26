use std::sync::Arc;

/// Motion that another system gives a creature in place of the cycle by speed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MotionLead {
  /// Holds the current pose, for a body that falls limp and keeps only its hands and face from the motion.
  Hold,
  /// Stands, even while its record moves.
  Stand,
  /// Plays the named whole-body motion from its start.
  Stagger(Arc<str>),
}
