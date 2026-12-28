use xrf_math::glam::Vec3;
use xrf_navigation_mesh::NavigationMesh;

/// Walking on the level's navigation mesh without the physics world, as every creature but the player does (Unreal
/// `MOVE_NavWalking`).
///
/// Its velocity and heading come already limited from the creature's controller.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NavWalkMode;

impl NavWalkMode {
  /// Returns `position` moved by `offset` along the ground of `mesh`, and along its walls where they stop it.
  ///
  /// A creature without an offset, off the mesh or on a level without one stays where it is.
  pub(crate) fn walk(position: Vec3, offset: Vec3, mesh: Option<&NavigationMesh>) -> Vec3 {
    mesh
      .filter(|_| offset != Vec3::ZERO)
      .and_then(|mesh| {
        Some(
          mesh
            .move_along(mesh.find_standing(position)?, position + offset)
            .position,
        )
      })
      .unwrap_or(position)
  }
}
