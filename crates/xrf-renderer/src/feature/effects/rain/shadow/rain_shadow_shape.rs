use crate::feature::lighting::shadows::top_down::top_down_shape::TopDownShape;

/// A rain shadow map's texels across and the metres it reaches down, as the rain and the wetting read it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RainShadowShape {
  pub texels: f32,
  pub reach: f32,
}

impl RainShadowShape {
  /// The shape of a cover drawn as `shape`.
  pub(crate) fn of(shape: TopDownShape) -> Self {
    Self {
      texels: shape.resolution as f32,
      reach: shape.depth,
    }
  }
}
