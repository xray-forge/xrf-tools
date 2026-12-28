use xray_ogf::{OgfSlideWindow, OgfSwiDataChunk};
use xrf_collections::HashSet;
use xrf_geometry::{LevelTolerance, Mesh, MeshLevels, MeshVertex};
use xrf_math::Vector3d;

use crate::object::compile::ogf_export_chunks::OgfExportChunks;

/// Detail levels of the children of a progressive object, where the SDK's export writes one for every vertex dropped by
/// `VIPM_Convert`.
///
/// The engine draws a child whole while its sphere covers enough of the screen, then steps evenly through its windows
/// as it shrinks. The step (`calcLOD`) is the root of how far the area is from `ps_r__GLOD_ssa_end` to
/// `ps_r__GLOD_ssa_start`. The size of a pixel on the child is thus known for each level at any resolution. Every
/// vertex left out by a level stays within half a pixel, so the change does not show.
pub(crate) struct ChildLevels;

impl ChildLevels {
  /// Levels of a child, the whole one included.
  const COUNT: u16 = 4;

  /// Metres covered by a pixel on a child of one metre radius when the engine starts to leave the whole level.
  ///
  /// It assumes a 16:9 screen, a 55 degree field of view and the default geometry quality, and grows with the root of
  /// the radius.
  const PIXEL_AT_START: f32 = 0.023;

  /// Screen area at which the coarsest level is drawn, as a share of the start area:
  /// `(ps_r__GLOD_ssa_end / ps_r__GLOD_ssa_start)^2`.
  const AREA_AT_END: f32 = 1.0 / 16.0;

  /// Pixels a surface may lie off and its texture may slide.
  const DISTANCE_LIMIT: f32 = 0.5;

  /// Longest difference of two unit normals at the start, about 17 degrees.
  ///
  /// It grows with the size of a pixel, as [`Self::WEIGHT_LIMIT`] does.
  const NORMAL_LIMIT: f32 = 0.3;

  /// Share of its weight a vertex may give to other bones at the start.
  const WEIGHT_LIMIT: f32 = 0.2;

  /// Adds detail levels to each of `children`, the whole children of one object.
  pub(crate) fn add_to<'a>(children: impl Iterator<Item = &'a mut MeshLevels>) {
    let children: Vec<&mut MeshLevels> = children.collect();
    let shared: HashSet<[u32; 3]> = Self::find_shared_places(&children);

    for child in children {
      let tolerances: Vec<LevelTolerance> = Self::get_tolerances(&child.mesh);
      let mesh: Mesh<u16> = std::mem::take(&mut child.mesh);

      *child = MeshLevels::build(mesh, &tolerances, |vertex| shared.contains(&Self::get_place(vertex)));
    }
  }

  /// Returns the sliding windows chunk of `child`, or `None` for one always drawn whole.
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

  /// Returns the tolerance of each coarser level of `child`, at the largest size it is drawn at.
  fn get_tolerances(child: &Mesh<u16>) -> Vec<LevelTolerance> {
    let positions = child.vertices.iter().map(|vertex: &MeshVertex| &vertex.position);
    let radius: f32 = OgfExportChunks::get_sphere(&OgfExportChunks::get_bounds(positions)).radius;

    (1..Self::COUNT)
      .map(|level| {
        // A level covers the factors within half a step of its own.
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

  /// Finds the positions where more than one of `children` has a vertex.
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

  /// Returns the position of `vertex` as comparable bits, a negative zero as a zero.
  fn get_place(vertex: &MeshVertex) -> [u32; 3] {
    let Vector3d { x, y, z } = vertex.position;

    [x, y, z].map(|axis| (axis + 0.0).to_bits())
  }
}
