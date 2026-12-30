//! Definition of a rig.

pub(crate) mod hit_shape_kind;
pub(crate) mod joint_limit;
pub(crate) mod rig_bone;
pub(crate) mod rig_definition;
pub(crate) mod rig_joint;
pub(crate) mod rig_joint_kind;
pub(crate) mod rig_mask;

pub use hit_shape_kind::HitShapeKind;
pub use joint_limit::JointLimit;
pub use rig_bone::RigBone;
pub use rig_definition::RigDefinition;
pub use rig_joint::RigJoint;
pub use rig_joint_kind::RigJointKind;
pub use rig_mask::RigMask;
