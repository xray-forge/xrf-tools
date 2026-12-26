use crate::feature::lighting::shadows::top_down::top_down_shape::TopDownShape;

/// Texels across a rain shadow map and the metres it reaches down.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RainShadowShape {
  pub texels: f32,
  pub reach: f32,
}

impl RainShadowShape {
  /// Returns the shape of a cover drawn as `shape`.
  pub(crate) fn of(shape: TopDownShape) -> Self {
    Self {
      texels: shape.resolution as f32,
      reach: shape.depth,
    }
  }
}
