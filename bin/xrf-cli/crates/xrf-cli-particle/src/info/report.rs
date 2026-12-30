use serde::Serialize;
use xray_particles::ParticlesFile;

/// Report of `xray-particle info`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ParticleInfoReport {
  effects: usize,
  groups: usize,
  version: u16,
}

impl ParticleInfoReport {
  pub(crate) fn new(file: &ParticlesFile) -> Self {
    Self {
      effects: file.effects.effects.len(),
      groups: file.groups.groups.len(),
      version: file.header.version,
    }
  }
}
