use xray_level::LevelVertex;
use xrf_math::{Vector2d, Vector3d};

use crate::{LevelVisualGeometry, SurfaceDress};

/// Row of square hilly surfaces as a level's visuals reach the decompiler, each a run of bare triangles.
#[derive(Clone, Copy)]
pub struct LevelHillFixture {
  /// Surfaces side by side along x, each with its own texture.
  pub surfaces: u32,
  /// Quads along each side of a surface, one metre each.
  pub side: u32,
}

impl LevelHillFixture {
  /// Returns the number of triangles in the row.
  pub const fn get_triangles_count(&self) -> usize {
    (self.surfaces * self.side * self.side * 2) as usize
  }

  /// Creates the geometry of every surface, in row order.
  pub fn render(&self) -> Vec<LevelVisualGeometry> {
    (0..self.surfaces).map(|index| self.render_surface(index)).collect()
  }

  fn render_surface(&self, index: u32) -> LevelVisualGeometry {
    let offset: u32 = index * self.side;
    let vertices: Vec<LevelVertex> = (0..self.side * self.side)
      .flat_map(|quad| {
        let (x, z): (u32, u32) = (offset + quad / self.side, quad % self.side);

        [(0, 0), (1, 1), (1, 0), (0, 0), (0, 1), (1, 1)]
          .map(|(right, forward)| Self::render_vertex((x + right) as f32, (z + forward) as f32))
      })
      .collect();

    LevelVisualGeometry {
      texture: format!("terrain\\terrain_{index}"),
      shader: String::from("default"),
      dress: SurfaceDress {
        compiler_shader: String::from(SurfaceDress::DEFAULT_SETTING),
        game_material: String::from(SurfaceDress::DEFAULT_SETTING),
      },
      indices: (0..vertices.len() as u16).collect(),
      vertices,
    }
  }

  /// Creates the hill vertex at `x`, `z`, with the slope's normal.
  fn render_vertex(x: f32, z: f32) -> LevelVertex {
    let (along_x, along_z): (f32, f32) = (x * 0.2, z * 0.15);
    let normal: Vector3d = Vector3d::new(
      -0.2 * along_x.cos() * along_z.cos(),
      1.0,
      0.15 * along_x.sin() * along_z.sin(),
    );

    LevelVertex {
      position: Vector3d::new(x, along_x.sin() * along_z.cos(), z),
      normal: &normal / normal.length(),
      tangent: None,
      binormal: None,
      texture_coordinate: Vector2d::new(x / 8.0, z / 8.0),
      lightmap_coordinate: None,
      color: None,
      hemi: 0,
    }
  }
}
