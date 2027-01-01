use std::sync::Arc;

use xray_particles::{ParticleEffect, ParticleGroup, ParticlesFile};
use xrf_collections::HashMap;

use crate::instance::particle_effect_instance::ParticleEffectInstance;
use crate::instance::particle_group_instance::ParticleGroupInstance;
use crate::instance::particle_instance::ParticleInstance;

/// `CPSLibrary`: the effects and groups of a `particles.xr` by exact, case-sensitive name.
#[derive(Default)]
pub struct ParticleLibrary {
  /// Effects in the order of the file.
  effects: Vec<Arc<ParticleEffect>>,
  effect_indices: HashMap<String, u32>,
  groups: HashMap<String, Arc<ParticleGroup>>,
}

impl ParticleLibrary {
  pub fn get_effect(&self, name: &str) -> Option<&Arc<ParticleEffect>> {
    self.get_effect_index(name).map(|index| &self.effects[index as usize])
  }

  pub fn get_group(&self, name: &str) -> Option<&Arc<ParticleGroup>> {
    self.groups.get(name)
  }

  /// Returns the index of a named effect, by which [`ParticleEffectInstance::get_index`] names it.
  pub fn get_effect_index(&self, name: &str) -> Option<u32> {
    self.effect_indices.get(name).copied()
  }

  /// Returns every effect, in the order of their indices.
  pub fn list_effects(&self) -> impl Iterator<Item = &Arc<ParticleEffect>> {
    self.effects.iter()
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
      .get_effect_index(name)
      .map(|index| ParticleEffectInstance::new(Arc::clone(&self.effects[index as usize]), index, seed))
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
    let mut effects: Vec<Arc<ParticleEffect>> = Vec::with_capacity(file.effects.effects.len());
    let mut effect_indices: HashMap<String, u32> = HashMap::with_capacity(file.effects.effects.len());

    for effect in file.effects.effects {
      // Of effects that share a name, the last is the one kept.
      if let Some(index) = effect_indices.get(&effect.name) {
        effects[*index as usize] = Arc::new(effect);
      } else {
        effect_indices.insert(effect.name.clone(), effects.len() as u32);
        effects.push(Arc::new(effect));
      }
    }

    Self {
      effects,
      effect_indices,
      groups: file
        .groups
        .groups
        .into_iter()
        .map(|group| (group.name.clone(), Arc::new(group)))
        .collect(),
    }
  }
}
