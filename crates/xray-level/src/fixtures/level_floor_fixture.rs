use xray_ogf::{OgfGeometryContainerChunk, OgfHeaderChunk, OgfModelType};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_testing::SyntheticNoise;

use crate::fixtures::level_floor::LevelFloor;
use crate::{
  LevelGeomPacker, LevelGeomRange, LevelGeomVertexElement, LevelHeaderChunk, LevelVertexDeclaration, LevelVertexLayout,
  LevelVertexStored, LevelVisual, LevelVisualsChunk,
};

/// Flat square floor of drawable tiles in the vertex-lit declaration, its vertices a metre apart.
#[derive(Clone, Copy)]
pub struct LevelFloorFixture {
  /// Quads a side of one tile.
  pub tile: u32,
  /// Tiles a side of the floor.
  pub tiles: u32,
}

impl LevelFloorFixture {
  /// Number of compiler shaders the tiles' visuals name in turn.
  pub const SHADERS: u32 = 64;

  /// Returns the tile count of the floor.
  pub const fn get_tiles_count(&self) -> u32 {
    self.tiles * self.tiles
  }

  /// Returns the vertex count of one tile.
  pub const fn get_tile_vertices_count(&self) -> u32 {
    (self.tile + 1) * (self.tile + 1)
  }

  /// Builds the vertices of tile number `tile` as `level.geom` stores them.
  ///
  /// # Panics
  ///
  /// Never: the vertex-lit declaration lays out every attribute written.
  pub fn render_tile_vertices(&self, tile: u32) -> Vec<u8> {
    let layout: LevelVertexLayout = LevelVertexLayout::of_declaration(&LevelVertexDeclaration::get_vertex_lit())
      .expect("the vertex-lit declaration has a layout");
    let stride: usize = layout.get_stride() as usize;
    let side: u32 = self.tile + 1;
    let (tile_x, tile_z): (u32, u32) = (tile / self.tiles, tile % self.tiles);
    let mut bytes: Vec<u8> = vec![0; self.get_tile_vertices_count() as usize * stride];

    for (index, vertex) in bytes.chunks_exact_mut(stride).enumerate() {
      let (x, z): (u32, u32) = (index as u32 / side, index as u32 % side);
      let noise: u8 = SyntheticNoise::hash(x, z) as u8;

      LevelVertexStored {
        position: Vector3d::new((tile_x * self.tile + x) as f32, 0.0, (tile_z * self.tile + z) as f32),
        normal: Some([128, 255, 128, noise]),
        tangent: Some([255, 128, 128, noise]),
        binormal: Some([128, 128, 255, noise]),
        color: Some([noise, noise, noise, 255]),
        texture_coordinate: Some([(x * 512) as i16, (z * 512) as i16, 0, 0]),
        lightmap_coordinate: None,
      }
      .write_into(&layout, vertex)
      .expect("a vertex-lit vertex fits its stride");
    }

    bytes
  }

  /// Builds the indices every tile shares, two upward-facing triangles a quad.
  pub fn render_tile_indices(&self) -> Vec<u16> {
    let side: u32 = self.tile + 1;

    (0..self.tile * self.tile)
      .flat_map(|quad| {
        let corner: u32 = quad / self.tile * side + quad % self.tile;

        [
          corner,
          corner + 1,
          corner + side,
          corner + side,
          corner + 1,
          corner + side + 1,
        ]
        .map(|index| index as u16)
      })
      .collect()
  }

  /// Builds the floor as a level build packs it.
  ///
  /// # Panics
  ///
  /// Never: a whole tile fits a buffer.
  pub fn render(&self) -> LevelFloor {
    let declaration: Vec<LevelGeomVertexElement> = LevelVertexDeclaration::get_vertex_lit();
    let indices: Vec<u16> = self.render_tile_indices();
    let mut packer: LevelGeomPacker = LevelGeomPacker::default();
    let mut visuals: Vec<LevelVisual> = (0..self.get_tiles_count())
      .map(|tile| {
        let vertices: LevelGeomRange = packer
          .add_vertices(&declaration, &self.render_tile_vertices(tile))
          .expect("a tile's vertices fit a buffer");
        let ranged: LevelGeomRange = packer.add_indices(&indices).expect("a tile's indices fit a buffer");

        LevelVisual {
          geometry: Some(OgfGeometryContainerChunk {
            vertex_buffer_id: vertices.buffer,
            vertex_base: vertices.start,
            vertex_count: self.get_tile_vertices_count(),
            index_buffer_id: ranged.buffer,
            index_base: ranged.start,
            index_count: indices.len() as u32,
          }),
          ..Self::render_visual(OgfModelType::Normal, (tile % Self::SHADERS) as u16)
        }
      })
      .collect();

    visuals.push(LevelVisual {
      children: (0..self.get_tiles_count()).collect(),
      ..Self::render_visual(OgfModelType::Hierarchy, 0)
    });

    LevelFloor {
      buffers: packer.into_buffers(
        LevelHeaderChunk {
          xrlc_version: 14,
          xrlc_quality: 0,
        },
        Vec::new(),
      ),
      visuals: LevelVisualsChunk { visuals },
    }
  }

  /// Creates a visual without geometry or children.
  fn render_visual(model_type: OgfModelType, shader: u16) -> LevelVisual {
    LevelVisual {
      header: OgfHeaderChunk {
        version: 4,
        model_type: model_type.to_raw(),
        shader_id: shader,
        bounding_box: Aabb {
          min: Vector3d::ZERO,
          max: Vector3d::ZERO,
        },
        bounding_sphere: Sphere {
          center: Vector3d::ZERO,
          radius: 0.0,
        },
      },
      texture: None,
      geometry: None,
      fastpath: None,
      children: Vec::new(),
      tree: None,
      lod: None,
      swi: None,
      swi_container: None,
    }
  }
}
