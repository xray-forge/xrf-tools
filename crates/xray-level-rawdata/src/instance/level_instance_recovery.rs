use xray_object_rawdata::LevelVisualGeometry;
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_math::Vector3d;

use crate::geometry::level_collision_index::LevelCollisionIndex;
use crate::instance::level_instance_library::LevelInstanceLibrary;
use crate::instance::level_instance_matcher::LevelInstanceMatcher;
use crate::instance::level_instance_mesh::LevelInstanceMesh;
use crate::instance::level_instance_placement::LevelInstancePlacement;
use crate::instance::level_instance_triangles::LevelInstanceTriangles;

/// Library objects found placed in a level's static geometry, and the triangles they take out of each visual.
pub(crate) struct LevelInstanceRecovery {
  pub(crate) placements: Vec<LevelInstancePlacement>,
  /// Sorted indices of the triangles taken, by sector and by visual within it.
  pub(crate) taken: Vec<Vec<Vec<u32>>>,
}

impl LevelInstanceRecovery {
  /// Finds the placements of `library`'s objects in the static visuals of `sectors`.
  ///
  /// With `collision`, the collision-only triangles of each placement cover their faces there, so they come back with
  /// the placement.
  ///
  /// # Errors
  ///
  /// Returns an error when a placement has no transform the editor can save.
  pub(crate) fn find(
    library: &LevelInstanceLibrary,
    sectors: &[&[LevelVisualGeometry]],
    mut collision: Option<&mut LevelCollisionIndex>,
  ) -> XrfResult<Self> {
    // Sector of each visual, and its index there.
    let owners: Vec<(usize, usize)> = sectors
      .iter()
      .enumerate()
      .flat_map(|(sector, visuals)| (0..visuals.len()).map(move |visual| (sector, visual)))
      .collect();
    let visuals: Vec<&LevelVisualGeometry> = sectors.iter().flat_map(|visuals| visuals.iter()).collect();
    let mut index: LevelInstanceTriangles = LevelInstanceTriangles::new(library, &visuals);
    let matches = LevelInstanceMatcher::find(&library.objects, &mut index, LevelInstanceMatcher::COVERAGE);
    let mut taken: Vec<Vec<Vec<u32>>> = sectors.iter().map(|visuals| vec![Vec::new(); visuals.len()]).collect();
    let mut placements: Vec<LevelInstancePlacement> = Vec::with_capacity(matches.len());

    for found in &matches {
      let object = &library.objects[found.object];
      // Triangles taken from each sector, by the whole placement and by each mesh.
      let mut held: BTreeMap<usize, usize> = BTreeMap::new();
      let mut held_by_mesh: Vec<BTreeMap<usize, usize>> = vec![BTreeMap::new(); object.meshes.len()];

      for claim in &found.claimed {
        let triangle = &index.triangles[claim.triangle as usize];
        let (sector, visual) = owners[triangle.visual as usize];

        *held.entry(sector).or_default() += 1;

        if let Some(counts) = held_by_mesh.get_mut(claim.mesh) {
          *counts.entry(sector).or_default() += 1;
        }

        taken[sector][visual].push(triangle.index);
      }

      if let Some(collision) = collision.as_deref_mut() {
        for points in &object.collision {
          collision.cover_instance(&points.map(|point| {
            let placed = found.fit.apply(point);

            Vector3d::new(placed.x as f32, placed.y as f32, placed.z as f32)
          }));
        }
      }

      let sector: usize = Self::get_most_held(held).unwrap_or(0);

      placements.push(LevelInstancePlacement {
        reference: object.reference.clone(),
        path: object.path.clone(),
        object: String::new(),
        meshes: object
          .meshes
          .iter()
          .zip(held_by_mesh)
          .map(|(name, held)| LevelInstanceMesh {
            name: name.clone(),
            sector: u16::try_from(Self::get_most_held(held).unwrap_or(sector)).unwrap_or(u16::MAX),
          })
          .collect(),
        transform: found.fit.to_transform()?,
        coverage: found.coverage,
        error: found.error,
        triangles: found.claimed.len(),
      });
    }

    for triangles in taken.iter_mut().flatten() {
      triangles.sort_unstable();
      triangles.dedup();
    }

    Ok(Self { placements, taken })
  }

  /// Returns the sector with the most triangles, the lowest numbered of a tie, or `None` for no triangles.
  fn get_most_held(held: BTreeMap<usize, usize>) -> Option<usize> {
    held
      .into_iter()
      .max_by_key(|(sector, count)| (*count, std::cmp::Reverse(*sector)))
      .map(|(sector, _)| sector)
  }
}
