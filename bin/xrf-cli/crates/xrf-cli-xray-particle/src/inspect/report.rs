use serde::Serialize;
use xray_particles::{ParticleEffect, ParticleGroup};

/// Report of `xray-particle inspect`: the whole effect or group of the name, or both when they share it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ParticleInspectReport<'a> {
  pub effect: Option<&'a ParticleEffect>,
  pub group: Option<&'a ParticleGroup>,
}
