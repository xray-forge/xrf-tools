use std::sync::Arc;

use xrf_collections::HashMap;

use crate::data::effect::particle_effect::ParticleEffect;
use crate::data::group::particle_group::ParticleGroup;
use crate::particles_file::ParticlesFile;
use crate::simulation::instance::particle_effect_instance::ParticleEffectInstance;
use crate::simulation::instance::particle_group_instance::ParticleGroupInstance;
use crate::simulation::instance::particle_instance::ParticleInstance;

/// `CPSLibrary`: the effects and groups of a `particles.xr` by exact, case-sensitive name.
#[derive(Default)]
pub struct ParticleLibrary {
  effects: HashMap<String, Arc<ParticleEffect>>,
  groups: HashMap<String, Arc<ParticleGroup>>,
}

impl ParticleLibrary {
  pub fn get_effect(&self, name: &str) -> Option<&Arc<ParticleEffect>> {
    self.effects.get(name)
  }

  pub fn get_group(&self, name: &str) -> Option<&Arc<ParticleGroup>> {
    self.groups.get(name)
  }

  /// Returns every effect with its name, in no particular order.
  pub fn list_effects(&self) -> impl Iterator<Item = (&str, &Arc<ParticleEffect>)> {
    self.effects.iter().map(|(name, effect)| (name.as_str(), effect))
  }

  pub fn get_effect_count(&self) -> usize {
    self.effects.len()
  }

  pub fn get_group_count(&self) -> usize {
    self.groups.len()
  }

  /// Creates a stopped copy of a named effect, `model_CreatePE`.
  pub fn create_effect(&self, name: &str, seed: i32) -> Option<ParticleEffectInstance> {
    self
      .effects
      .get(name)
      .map(|effect| ParticleEffectInstance::new(Arc::clone(effect), seed))
  }

  /// Creates a stopped copy of the effect with that name, or else of the group: `model_CreateParticles`.
  pub fn create(&self, name: &str, seed: i32) -> Option<ParticleInstance> {
    if let Some(effect) = self.create_effect(name, seed) {
      return Some(ParticleInstance::Effect(effect));
    }

    self
      .groups
      .get(name)
      .map(|group| ParticleInstance::Group(ParticleGroupInstance::new(Arc::clone(group), self, seed)))
  }
}

impl From<ParticlesFile> for ParticleLibrary {
  fn from(file: ParticlesFile) -> Self {
    Self {
      effects: file
        .effects
        .effects
        .into_iter()
        .map(|effect| (effect.name.clone(), Arc::new(effect)))
        .collect(),
      groups: file
        .groups
        .groups
        .into_iter()
        .map(|group| (group.name.clone(), Arc::new(group)))
        .collect(),
    }
  }
}
