use serde::Serialize;

use crate::find::particle_find_reason::ParticleFindReason;
use crate::list::particle_list_entry::ParticleListEntry;

/// Effect or group that matches a query, with every way it matched.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ParticleFindMatch {
  #[serde(flatten)]
  pub entry: ParticleListEntry,
  pub reasons: Vec<ParticleFindReason>,
}
