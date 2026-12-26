use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::object::decompile::geometry::index_chains::IndexChains;
use crate::object::decompile::geometry::source::bone_influences::BoneInfluences;
use crate::object::decompile::geometry::source::ogf_surface::OgfSurface;
use crate::object::decompile::geometry::welded_face::WeldedFace;

/// Exported triangles of every surface welded into one mesh.
///
/// Each distinct position, bones and weights makes a point, in first-use order. Weights count because `VPack` moves a
/// vertex onto a neighbour within a millimetre, so two source points can share a position and bones.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WeldedMesh {
  pub(crate) points: Vec<Vector3d>,
  /// Bones and weights of each point from the first corner reaching it, by index into the OGF's bones.
  ///
  /// Every corner welded into a point carries alike weights.
  pub(crate) point_influences: Vec<BoneInfluences>,
  pub(crate) faces: Vec<WeldedFace>,
}

impl WeldedMesh {
  /// Welds the triangles of every surface into one mesh.
  ///
  /// # Errors
  ///
  /// Returns an error when the points outnumber a `u32`, the index type of an `.object`.
  pub(crate) fn weld(surfaces: &[OgfSurface]) -> XrfResult<Self> {
    let mut points: Vec<Vector3d> = Vec::new();
    let mut point_influences: Vec<BoneInfluences> = Vec::new();
    // Points by position and set of bones, told apart by their weights.
    let corners: usize = surfaces.iter().map(|surface| surface.triangles.len() * 3).sum();
    let mut points_of_key: IndexChains<[u32; 3 + BoneInfluences::CAPACITY]> = IndexChains::with_capacity(corners);
    let mut faces: Vec<WeldedFace> = Vec::new();

    for (surface_index, surface) in surfaces.iter().enumerate() {
      for corners in &surface.triangles {
        let mut face_points: [u32; 3] = [0; 3];

        for (point, corner) in face_points.iter_mut().zip(corners) {
          let key: [u32; 3 + BoneInfluences::CAPACITY] = corner.get_weld_key();
          let existing: Option<u32> = points_of_key
            .get(&key)
            .find(|candidate| point_influences[*candidate as usize].is_alike(&corner.influences));

          *point = match existing {
            Some(existing) => existing,
            None => {
              let added: u32 = u32::try_from(points.len())
                .map_err(|_| XrfError::invalid("A decompiled mesh has more points than a u32 indexes"))?;

              points.push(corner.position);
              point_influences.push(corner.influences);
              points_of_key.push(key, added);

              added
            }
          };
        }

        faces.push(WeldedFace {
          points: face_points,
          corners: *corners,
          surface: surface_index,
          is_two_sided: false,
        });
      }
    }

    Ok(Self {
      points,
      point_influences,
      faces,
    })
  }
}
