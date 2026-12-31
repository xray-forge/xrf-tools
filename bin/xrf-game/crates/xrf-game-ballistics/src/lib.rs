#![doc = include_str!("../README.md")]

pub(crate) mod config;
pub(crate) mod explosion;
pub(crate) mod flight;
pub(crate) mod hit;
pub(crate) mod projectile;
pub(crate) mod strike;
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
pub use crate::explosion::explosion_error::ExplosionError;
pub use crate::explosion::explosion_fragments::ExplosionFragments;
pub use crate::explosion::explosion_kind::ExplosionKind;
pub use crate::explosion::explosion_light::ExplosionLight;
pub use crate::explosion::explosions::Explosions;
pub use crate::flight::bullet::Bullet;
pub use crate::flight::bullet_density::BulletDensity;
pub use crate::flight::bullet_source::BulletSource;
pub use crate::flight::bullet_trajectory::BulletTrajectory;
pub use crate::hit::bullet_hit::BulletHit;
pub use crate::hit::bullet_hit_outcome::BulletHitOutcome;
pub use crate::projectile::projectile::Projectile;
pub use crate::projectile::projectile_context::ProjectileContext;
pub use crate::projectile::projectile_definition::ProjectileDefinition;
pub use crate::projectile::projectile_definitions::ProjectileDefinitions;
pub use crate::projectile::projectile_engine::ProjectileEngine;
pub use crate::projectile::projectile_fuse::ProjectileFuse;
pub use crate::projectile::projectile_kind::ProjectileKind;
pub use crate::projectile::projectile_light::ProjectileLight;
pub use crate::projectile::projectile_motion::ProjectileMotion;
pub use crate::projectile::projectile_step::ProjectileStep;
pub use crate::projectile::projectile_trail::ProjectileTrail;
pub use crate::projectile::projectiles::Projectiles;
pub use crate::strike::strike_context::StrikeContext;
pub use crate::strike::strike_target::StrikeTarget;
pub use crate::strike::strikes::Strikes;
pub use crate::system::ballistics::Ballistics;
pub use crate::system::ballistics_context::BallisticsContext;
pub use crate::target::body_part::BodyPart;
pub use crate::target::body_ray_hit::BodyRayHit;
pub use crate::target::body_sweep_hit::BodySweepHit;
pub use crate::target::bullet_target::BulletTarget;
pub use crate::target::bullet_targets::BulletTargets;
