use crate::object::decompile::geometry::index_chains::IndexChains;
use crate::object::decompile::geometry::source::ogf_corner::OgfCorner;
use crate::object::decompile::geometry::welded_face::WeldedFace;

/// Drops the faces an export wrote again: a face of the same surface on the same points, wound the same way, with the
/// same corners, draws nothing the first did not.
///
/// `CExportObjectOGF::PrepareMESH` walks a two-sided surface twice, writing every face and its mirror again onto the
/// same vertices: SoC's `plitka_br1` holds each of its 1,320 two-sided faces four times. A mirror, wound the other way,
/// is no repeat; [`super::two_sided_pairs::TwoSidedPairs`] folds it.
pub(crate) struct RepeatedFaces;

impl RepeatedFaces {
  pub(crate) fn drop_repeats(faces: Vec<WeldedFace>) -> Vec<WeldedFace> {
    // The kept faces' turned corners, filed by surface and turned points.
    let mut kept: Vec<[OgfCorner; 3]> = Vec::with_capacity(faces.len());
    let mut kept_by_key: IndexChains<(usize, [u32; 3])> = IndexChains::with_capacity(faces.len());

    faces
      .into_iter()
      .filter(|face| {
        let (points, corners) = Self::get_rotated(face);
        let key: (usize, [u32; 3]) = (face.surface, points);

        if kept_by_key.get(&key).any(|index| kept[index as usize] == corners) {
          false
        } else {
          kept_by_key.push(key, u32::try_from(kept.len()).expect("fewer faces than a u32 numbers"));
          kept.push(corners);
          true
        }
      })
      .collect()
  }

  /// The face's points and corners turned to start at its lowest point, keeping their winding, so every start of one
  /// winding gives one key.
  fn get_rotated(face: &WeldedFace) -> ([u32; 3], [OgfCorner; 3]) {
    let start: usize = (0..3).min_by_key(|index| face.points[*index]).unwrap_or(0);

    (
      std::array::from_fn(|index| face.points[(start + index) % 3]),
      std::array::from_fn(|index| face.corners[(start + index) % 3]),
    )
  }
}
