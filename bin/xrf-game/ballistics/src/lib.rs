#![doc = include_str!("../README.md")]

pub(crate) mod config;
pub(crate) mod flight;
pub(crate) mod hit;
pub(crate) mod shot;
pub(crate) mod system;
pub(crate) mod target;

#[cfg(test)]
mod tests;

pub use crate::config::ballistics_config::BallisticsConfig;
pub use crate::config::bullet_material::BulletMaterial;
pub use crate::config::bullet_materials::BulletMaterials;
pub use crate::flight::bullet::Bullet;
pub use crate::flight::bullet_density::BulletDensity;
pub use crate::flight::bullet_trajectory::BulletTrajectory;
pub use crate::hit::bullet_hit::BulletHit;
pub use crate::hit::bullet_hit_outcome::BulletHitOutcome;
pub use crate::shot::bullet_shot::BulletShot;
pub use crate::system::ballistics::Ballistics;
pub use crate::system::ballistics_context::BallisticsContext;
pub use crate::target::body_ray_hit::BodyRayHit;
pub use crate::target::bullet_target::BulletTarget;
pub use crate::target::bullet_targets::BulletTargets;
