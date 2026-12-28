use xrf_math::glam::Vec3;
use xrf_navigation_mesh::{NavigationLinkKind, NavigationMesh};

/// Search of a level's mesh for floor a creature off it may come down to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FloorSearch;

impl FloorSearch {
  /// Metres between the points searched.
  const SPACING: f32 = 0.7;

  /// Returns the points of `mesh` within `reach` metres beside `feet`, level with them or under them by no more than a
  /// creature drops, the nearest first.
  pub(crate) fn list_below(mesh: &NavigationMesh, feet: Vec3, reach: f32) -> Vec<Vec3> {
    let most: i32 = (reach / Self::SPACING) as i32;
    let mut found: Vec<Vec3> = (-most..=most)
      .flat_map(|column| (-most..=most).map(move |row| Vec3::new(column as f32, 0.0, row as f32) * Self::SPACING))
      .filter(|aside| aside.length() <= reach)
      .filter_map(|aside| {
        // The mesh prefers floor up to a step over the point asked, and this one must not lie over the feet.
        let point: Vec3 = feet + aside - Vec3::Y * NavigationLinkKind::MAX_STEP;

        Some(mesh.find_ground(point, 0.0)?.position)
      })
      .filter(|ground| (0.0..=NavigationLinkKind::MAX_DROP).contains(&(feet.y - ground.y)))
      .collect();

    found.sort_by(|ground, other| {
      let measure = |ground: &Vec3| (ground - feet).with_y(0.0).length_squared();

      measure(ground).total_cmp(&measure(other))
    });

    found
  }
}
