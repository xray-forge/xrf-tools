use oxijolt::BodyId;

/// An obstacle in a [`crate::PhysicsWorld`], as its creation returned it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObstacleId(pub(crate) BodyId);
