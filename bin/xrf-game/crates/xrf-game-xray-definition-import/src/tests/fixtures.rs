use uuid::Uuid;
use xray_spawn::{GraphHeader, Patrol, SpawnGraphsChunk, SpawnPlacedObjects};
use xrf_collections::HashMap;

use crate::import::xray_spawn::XraySpawn;

/// Creates a spawn of `objects` and `patrols`, whose graph has the levels of `objects` and no vertex.
pub(crate) fn create_spawn(objects: SpawnPlacedObjects, patrols: Vec<Patrol>) -> XraySpawn {
  XraySpawn {
    graph: SpawnGraphsChunk {
      header: GraphHeader {
        version: 10,
        vertices_count: 0,
        edges_count: 0,
        points_count: 0,
        guid: Uuid::nil(),
        levels_count: 0,
      },
      levels: objects.levels.clone(),
      vertices: Vec::new(),
      edges: Vec::new(),
      points: Vec::new(),
      cross_tables: Vec::new(),
    },
    objects,
    patrols,
    released: HashMap::default(),
  }
}
