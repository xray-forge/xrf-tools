use oxijolt::BodyId;

/// Handle of an obstacle, valid only in the [`crate::PhysicsWorld`] that created it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObstacleId(pub(crate) BodyId);
