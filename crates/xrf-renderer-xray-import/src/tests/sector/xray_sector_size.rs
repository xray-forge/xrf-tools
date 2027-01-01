use xray_level::{LevelSectorComposition, LevelVisualsChunk};
use xrf_renderer_contract::{StaticSector, StaticSectorSize};

use crate::sector::xray_sector_size::XraySectorSize;
use crate::tests::sector::level_fixtures::{
  import_sector, new_drawable, new_geometry, new_hierarchy, new_tree, new_visuals,
};

// The bound is exact when every visual can be read and none is progressive.
#[test]
fn test_measures_what_a_fully_read_sector_holds() {
  // Two baked visuals that share a range, one with its own, and one mesh in two places.
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2, 3, 4, 5]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
    new_tree(1, 0, 2, 3, 100.0),
    new_tree(1, 0, 2, 3, -100.0),
  ]);

  let size: StaticSectorSize = XraySectorSize::measure(&run, &LevelSectorComposition::of(&run, 0));
  let sector: StaticSector = import_sector(&run, None, new_geometry()).sector;

  assert_eq!(
    size,
    StaticSectorSize {
      baked_vertices: 4,
      mesh_vertices: 2,
      indices: 12,
    }
  );
  assert_eq!(u64::from(sector.baked.get_vertex_count()), size.baked_vertices);
  assert_eq!(
    u64::from(sector.meshes[0].geometry.get_vertex_count()),
    size.mesh_vertices
  );
  assert_eq!(
    (sector.baked.indices.len() + sector.meshes[0].geometry.indices.len()) as u64,
    size.indices
  );
}
