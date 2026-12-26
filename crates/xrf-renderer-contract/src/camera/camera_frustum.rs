use xrf_math::glam::Vec4;

/// Six planes of a view in renderer space, pointing inwards and normalized so a sphere tests by its radius.
#[derive(Clone, Copy, Debug)]
pub struct CameraFrustum {
  /// Left, right, bottom, top, far and near planes.
  pub planes: [Vec4; 6],
}

impl CameraFrustum {
  /// Index of the near plane.
  const NEAR: usize = 5;
  /// Plane that rejects nothing.
  const OPEN: Vec4 = Vec4::W;

  /// Returns the frustum without its near plane, for a draw that clamps depth instead of clipping it.
  pub fn without_near(mut self) -> Self {
    self.planes[Self::NEAR] = Self::OPEN;
    self
  }

  /// Returns whether any part of a world sphere, given as centre and radius, is inside the frustum.
  pub fn reaches(&self, sphere: Vec4) -> bool {
    self
      .planes
      .iter()
      .all(|plane| plane.truncate().dot(sphere.truncate()) + plane.w >= -sphere.w)
  }
}
