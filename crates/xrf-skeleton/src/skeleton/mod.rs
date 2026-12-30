//! Bones and what they are to physics and to bullets.

pub(crate) mod bone;
pub(crate) mod bone_joint;
pub(crate) mod hit_shape;
pub(crate) mod joint_limit;
pub(crate) mod skeleton;

pub use bone::Bone;
pub use bone_joint::BoneJoint;
pub use hit_shape::HitShape;
pub use joint_limit::JointLimit;
pub use skeleton::Skeleton;
