use crate::feature::lighting::shadows::atlas::light_shadow_face::LightShadowFace;

/// A light's faces at one size, one for a spot and six for a point, and the planes they were drawn between.
#[derive(Clone, Debug)]
pub(crate) struct LightShadowSet {
  /// Side of the square every face was asked at, in texels.
  pub size: u32,
  pub near: f32,
  pub far: f32,
  pub faces: Vec<LightShadowFace>,
}

impl LightShadowSet {
  /// Returns whether every face is drawn; until then the light does not use them.
  pub(crate) fn is_drawn(&self) -> bool {
    self.faces.iter().all(|face| face.drawn.is_some())
  }

  /// Returns whether the light's faces got smaller squares than asked because the atlas was full.
  pub(crate) fn is_shrunk(&self) -> bool {
    self.faces.first().is_some_and(|face| face.tile.size < self.size)
  }
}
