use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;

use crate::build::mesh_assembler::MeshAssembler;
use crate::heightfield::walkable_heightfield::WalkableHeightfield;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::recast::recast_field::RecastField;
use crate::recast::tile_mesher::TileMesher;
use crate::tile::tile_cells::TileCells;
use crate::tile::tile_frame::TileFrame;
use crate::tile::tile_mesh::TileMesh;

/// Builds navigation meshes from walkable cells.
#[derive(Clone, Copy, Debug)]
pub struct NavigationMeshBuilder;

impl NavigationMeshBuilder {
  /// Revision of the meshes built, for the key of a cache. Raise it when the same cells give another mesh, or a mesh
  /// saves other bytes.
  pub const REVISION: u32 = 1;

  /// Builds the mesh of `heightfield`, its tiles in parallel on the caller's pool.
  ///
  /// The same cells give the same mesh on any number of threads.
  ///
  /// # Errors
  ///
  /// Returns an error when the cells span more than 3 km of height, a tile holds more floors, regions or corners than
  /// Recast counts, or a link starts or ends off the mesh.
  pub fn build(heightfield: &WalkableHeightfield) -> XrfResult<NavigationMesh> {
    let heights = heightfield.get_cells().iter().map(|cell| cell.height);
    let lowest: f32 = heights.clone().min_by(f32::total_cmp).unwrap_or(0.0);
    let highest: f32 = heights.max_by(f32::total_cmp).unwrap_or(0.0);

    XrfError::ensure(
      highest - lowest <= RecastField::MAX_HEIGHT,
      "Walkable cells span too much height",
    )?;

    let columns: u32 = heightfield.get_columns().div_ceil(TileCells::TILE_SIDE);
    let rows: u32 = heightfield.get_rows().div_ceil(TileCells::TILE_SIDE);
    let tiles: Vec<TileMesh> = (0..columns * rows)
      .into_par_iter()
      .map(|tile| {
        TileMesher::new(TileFrame {
          heightfield,
          column: tile % columns,
          row: tile / columns,
          lowest,
        })
        .build()
      })
      .collect::<XrfResult<Vec<TileMesh>>>()?;

    MeshAssembler::new(heightfield).assemble(tiles)
  }
}
