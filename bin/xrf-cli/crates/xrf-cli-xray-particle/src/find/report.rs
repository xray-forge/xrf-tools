use serde::Serialize;
use xray_particles::ParticleActionType;

use crate::find::particle_find_match::ParticleFindMatch;

/// Report of `xray-particle find`: the queries and every match, effects first, each in the library's order.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ParticleFindReport {
  pub textures: Vec<String>,
  pub shaders: Vec<String>,
  pub actions: Vec<ParticleActionType>,
  pub effects: Vec<String>,
  pub matches: Vec<ParticleFindMatch>,
}
