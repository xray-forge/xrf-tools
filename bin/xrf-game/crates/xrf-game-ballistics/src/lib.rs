#![doc = include_str!("../README.md")]

pub(crate) mod config;
pub(crate) mod explosion;
pub(crate) mod flight;
pub(crate) mod hit;
pub(crate) mod system;
pub(crate) mod target;

#[cfg(test)]
mod tests;

pub use crate::config::ballistics_config::BallisticsConfig;
pub use crate::config::bullet_material::BulletMaterial;
pub use crate::config::bullet_materials::BulletMaterials;
pub use crate::explosion::blast_target::BlastTarget;
pub use crate::explosion::explosion::Explosion;
pub use crate::explosion::explosion_blast::ExplosionBlast;
pub use crate::explosion::explosion_context::ExplosionContext;
pub use crate::explosion::explosion_definition::ExplosionDefinition;
pub use crate::explosion::explosion_definitions::ExplosionDefinitions;
pub use crate::explosion::explosion_fragments::ExplosionFragments;
pub use crate::explosion::explosion_kind::ExplosionKind;
pub use crate::explosion::explosions::Explosions;
pub use crate::flight::bullet::Bullet;
pub use crate::flight::bullet_density::BulletDensity;
pub use crate::flight::bullet_source::BulletSource;
pub use crate::flight::bullet_trajectory::BulletTrajectory;
pub use crate::hit::bullet_hit::BulletHit;
pub use crate::hit::bullet_hit_outcome::BulletHitOutcome;
pub use crate::system::ballistics::Ballistics;
pub use crate::system::ballistics_context::BallisticsContext;
pub use crate::target::body_ray_hit::BodyRayHit;
pub use crate::target::bullet_target::BulletTarget;
pub use crate::target::bullet_targets::BulletTargets;
