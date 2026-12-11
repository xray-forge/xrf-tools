use xrf_collections::HashSet;
use xrf_geometry::{LevelTolerance, Mesh, MeshLevels, MeshVertex};
use xrf_math::Vector3d;
use xrf_ogf::{OgfSlideWindow, OgfSwiDataChunk};

use crate::object::compile::ogf_export_chunks::OgfExportChunks;

/// The levels the children of a progressive object are drawn from by their size on screen, where the SDK's export
/// writes one for every vertex `VIPM_Convert` drops.
///
/// The engine draws a child whole while its sphere covers enough of the screen and, as it shrinks, steps through its
/// windows evenly by `calcLOD`: the root of how far the area is from `ps_r__GLOD_ssa_end` to `ps_r__GLOD_ssa_start`.
/// Where each level takes over is thus known, and so is how much of the child a pixel covers there, whatever the
/// resolution. Every vertex a level leaves out stays within half of that, so none shows as it takes over.
pub(crate) struct ChildLevels;

impl ChildLevels {
  /// Levels a child is drawn from, the whole one included.
  const COUNT: u16 = 4;

  /// How much a pixel covers of a child whose sphere has a radius of one metre when the engine starts to leave the
  /// whole one, on a 16:9 screen at a field of view of 55 degrees and the default geometry quality. It grows with the
  /// root of the radius.
  const PIXEL_AT_START: f32 = 0.023;

  /// The share of the screen area at the start the engine draws the coarsest level from:
  /// `(ps_r__GLOD_ssa_end / ps_r__GLOD_ssa_start)^2`.
  const AREA_AT_END: f32 = 1.0 / 16.0;

  /// The pixels a surface may lie off and its texture slide.
  const DISTANCE_LIMIT: f32 = 0.5;

  /// How long the difference of two unit normals may be at the start, about 17 degrees. It and the weight's limit grow
  /// with what a pixel covers, as the shading they change does.
  const NORMAL_LIMIT: f32 = 0.3;

  /// The share of its weight a vertex may give to other bones at the start.
  const WEIGHT_LIMIT: f32 = 0.2;

  /// Gives each of `children`, which make up one object and are whole, its levels.
  pub(crate) fn add_to<'a>(children: impl Iterator<Item = &'a mut MeshLevels>) {
    let children: Vec<&mut MeshLevels> = children.collect();
    let shared: HashSet<[u32; 3]> = Self::find_shared_places(&children);

    for child in children {
      let tolerances: Vec<LevelTolerance> = Self::get_tolerances(&child.mesh);
      let mesh: Mesh<u16> = std::mem::take(&mut child.mesh);

      *child = MeshLevels::build(mesh, &tolerances, |vertex| shared.contains(&Self::get_place(vertex)));
    }
  }

  /// The chunk the windows of `child` are stored in, or none for one always drawn whole.
  pub(crate) fn get_windows_chunk(child: &MeshLevels) -> Option<OgfSwiDataChunk> {
    (!child.windows.is_empty()).then(|| OgfSwiDataChunk {
      reserved: [0; 4],
      windows: child
        .windows
        .iter()
        .map(|window| OgfSlideWindow {
          offset: window.offset,
          num_tris: window.triangles,
          num_verts: window.vertices,
        })
        .collect(),
    })
  }

  /// What each coarser level of `child` may stray by, from the largest the engine draws it at.
  fn get_tolerances(child: &Mesh<u16>) -> Vec<LevelTolerance> {
    let positions = child.vertices.iter().map(|vertex: &MeshVertex| &vertex.position);
    let radius: f32 = OgfExportChunks::get_sphere(&OgfExportChunks::get_bounds(positions)).radius;

    (1..Self::COUNT)
      .map(|level| {
        // A level stands for the factors within half a step of its own.
        let factor: f32 = 1.0 - (f32::from(level) - 0.5) / f32::from(Self::COUNT - 1);
        let area: f32 = Self::AREA_AT_END + factor * factor * (1.0 - Self::AREA_AT_END);
        let growth: f32 = area.sqrt().recip();

        LevelTolerance {
          distance: Self::PIXEL_AT_START * radius.sqrt() * growth * Self::DISTANCE_LIMIT,
          normal: Self::NORMAL_LIMIT * growth,
          weight: Self::WEIGHT_LIMIT * growth,
        }
      })
      .collect()
  }

  /// The places more than one of `children` has a vertex at.
  fn find_shared_places(children: &[&mut MeshLevels]) -> HashSet<[u32; 3]> {
    let mut met: HashSet<[u32; 3]> = HashSet::new();
    let mut shared: HashSet<[u32; 3]> = HashSet::new();

    for child in children {
      let places: HashSet<[u32; 3]> = child.mesh.vertices.iter().map(Self::get_place).collect();

      for place in places {
        if !met.insert(place) {
          shared.insert(place);
        }
      }
    }

    shared
  }

  /// Where `vertex` stands, comparable: a negative zero as a zero.
  fn get_place(vertex: &MeshVertex) -> [u32; 3] {
    let Vector3d { x, y, z } = vertex.position;

    [x, y, z].map(|axis| (axis + 0.0).to_bits())
  }
}
