//! What a sector packs into at most, read from its visuals' headers before any geometry is read.

use xrf_level::{LevelSectorComposition, LevelVisualsChunk};

use crate::data::sector::sector_attributes::SectorAttributes;
use crate::pack::sector::sector_package::SectorPackage;
use crate::pack::sector::sector_packer::SectorPacker;
use crate::pack::sector::sector_size::SectorSize;
use crate::pack::tests::sector::level_fixtures::{
  GeomBuffer, new_drawable, new_geometry_fixture, new_hierarchy, new_lightmapped_declaration, new_lightmapped_vertex,
  new_open_geometry, new_tree, new_visuals,
};

/// Two baked drawables sharing a range, one of a range of its own, and one tree mesh standing in two places.
fn new_run() -> LevelVisualsChunk {
  new_visuals(&[
    new_hierarchy(&[1, 2, 3, 4, 5]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
    new_tree(1, 0, 2, 3, 100.0),
    new_tree(1, 0, 2, 3, -100.0),
  ])
}

// The size follows the packer's own rules, so where every drawable reads and none is progressive it is exact.
#[test]
fn test_sizes_what_a_fully_read_sector_packs_into() {
  let run: LevelVisualsChunk = new_run();
  let composition: LevelSectorComposition = LevelSectorComposition::of(&run, 0);
  let source = new_open_geometry(new_geometry_fixture(
    &[GeomBuffer {
      declaration: new_lightmapped_declaration(),
      vertices: (0..4)
        .map(|vertex| new_lightmapped_vertex(vertex as f32, 0.0, 1.0))
        .collect(),
    }],
    &[0, 1, 0, 1, 1, 0],
  ));
  let package: SectorPackage = SectorPacker::new(&run, None, &source).pack(0, &composition, SectorAttributes::all());
  let size: SectorSize = SectorSize::of(&run, &composition);
  let instance_vertices: u32 = package
    .description
    .instances
    .iter()
    .map(|group| group.geometry.vertex_count)
    .sum();
  let instance_indices: u32 = package
    .description
    .instances
    .iter()
    .map(|group| group.geometry.index_count)
    .sum();

  assert_eq!(
    size,
    SectorSize {
      baked_vertices: u64::from(package.description.geometry.vertex_count),
      instance_vertices: u64::from(instance_vertices),
      indices: u64::from(package.description.geometry.index_count + instance_indices),
    }
  );
  assert_eq!(
    (size.baked_vertices, size.instance_vertices, size.indices),
    (4, 2, 12),
    "a shared range and a placed mesh counted once"
  );
}

#[test]
fn test_sums_sectors_sized_apart() {
  let run: LevelVisualsChunk = new_run();
  let one: SectorSize = SectorSize::of(&run, &LevelSectorComposition::of(&run, 0));

  assert_eq!([one, one].into_iter().sum::<SectorSize>(), one + one);
  assert_eq!((one + one).indices, 2 * one.indices);
}
