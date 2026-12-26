use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_material::XraySurfaceDescriptor;
use xrf_particles::{ParticleCollider, ParticleEngineProfile, ParticleLibrary};

/// Definitions of a level's particles: effects and groups, engine profile, surface of each effect, and collision form.
pub struct RenderParticleDefinitions {
  pub library: Arc<ParticleLibrary>,
  pub profile: ParticleEngineProfile,
  pub surfaces: HashMap<String, XraySurfaceDescriptor>,
  pub collider: Option<Arc<dyn ParticleCollider>>,
}
