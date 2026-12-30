#![doc = include_str!("../README.md")]

pub(crate) mod find;
pub(crate) mod info;
pub(crate) mod inspect;
pub(crate) mod list;
pub(crate) mod particle_names;
pub(crate) mod particles_file_input;

#[cfg(test)]
pub(crate) mod fixtures;
mod particle_group;
mod particles_file_format;
#[cfg(test)]
mod tests;

pub use particle_group::ParticleGroup;
