#![doc = include_str!("../README.md")]

pub(crate) mod body;
pub(crate) mod hit_box;
pub(crate) mod pose;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::body::creature_bodies::CreatureBodies;
pub use crate::body::creature_bodies_context::CreatureBodiesContext;
pub use crate::body::creature_body::CreatureBody;
pub use crate::hit_box::body_ray::BodyRay;
pub use crate::hit_box::hit_box::HitBox;
pub use crate::hit_box::hit_box_cache::HitBoxCache;
pub use crate::hit_box::hit_box_set::HitBoxSet;
pub use crate::hit_box::skeleton_source::SkeletonSource;
pub use crate::pose::pose_clip::PoseClip;
pub use crate::pose::pose_sampler::PoseSampler;
