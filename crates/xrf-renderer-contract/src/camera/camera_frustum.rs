use xrf_math::glam::Vec4;

/// Six planes of a view in renderer space, pointing inwards and normalized so a sphere tests by its radius.
#[derive(Clone, Copy, Debug)]
pub struct CameraFrustum {
  pub planes: [Vec4; 6],
}

impl CameraFrustum {
  /// Returns whether any part of a world sphere, given as centre and radius, is inside the frustum.
  pub fn reaches(&self, sphere: Vec4) -> bool {
    self
      .planes
      .iter()
      .all(|plane| plane.truncate().dot(sphere.truncate()) + plane.w >= -sphere.w)
  }
}
