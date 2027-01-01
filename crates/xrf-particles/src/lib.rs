#![doc = include_str!("../README.md")]

pub(crate) mod actions;
pub(crate) mod domain;
pub(crate) mod instance;
pub(crate) mod particle_collider;
pub(crate) mod particle_engine_profile;
pub(crate) mod particle_library;
pub(crate) mod particle_update_context;
pub(crate) mod pool;
pub(crate) mod sprite;

#[cfg(test)]
mod tests;

pub use crate::instance::particle_effect_instance::ParticleEffectInstance;
pub use crate::instance::particle_group_instance::ParticleGroupInstance;
pub use crate::instance::particle_instance::ParticleInstance;
pub use crate::instance::particle_object::ParticleObject;
pub use crate::particle_collider::ParticleCollider;
pub use crate::particle_engine_profile::ParticleEngineProfile;
pub use crate::particle_library::ParticleLibrary;
pub use crate::particle_update_context::ParticleUpdateContext;
pub use crate::pool::particle::Particle;
pub use crate::pool::particle_bounds::ParticleBounds;
pub use crate::pool::particle_contact::ParticleContact;
pub use crate::pool::particle_pool::ParticlePool;
pub use crate::sprite::particle_alignment::ParticleAlignment;
pub use crate::sprite::particle_sprite_properties::ParticleSpriteProperties;
pub use crate::sprite::particle_texture_sheet::ParticleTextureSheet;
