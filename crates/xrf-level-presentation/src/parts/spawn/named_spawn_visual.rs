use std::sync::Arc;

use xrf_level_source::SpawnVisual;

/// Spawned visual read for the renderer, under the name the spawn requested.
pub struct NamedSpawnVisual<'a> {
  pub name: &'a str,
  pub visual: Arc<SpawnVisual>,
}
