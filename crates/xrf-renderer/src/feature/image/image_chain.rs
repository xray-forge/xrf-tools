use xrf_renderer_core::GraphTexture;

/// Resolved frame of a view: the image its viewport shows, and the frame at the drawn size that later passes read as
/// the scene.
///
/// Layers over the resolved image, the camera effects and refractive streaks, replace the shown image, and the
/// drawn-size frame too unless it was rescaled, so no history carries them.
#[derive(Clone, Copy)]
pub(crate) struct ImageChain {
  /// Frame at the drawn size: the resolved frame, or the last layer over it.
  pub resolved: GraphTexture,
  /// Image the viewport shows.
  pub shown: GraphTexture,
  /// Size of `shown`, the viewport's when rescaled.
  pub shown_size: (u32, u32),
  /// Whether `shown` was rescaled to the viewport's size.
  pub is_rescaled: bool,
}

impl ImageChain {
  /// Returns the chain with `layer` as its shown image, or unchanged for `None`.
  pub(crate) fn lay(self, layer: Option<GraphTexture>) -> Self {
    let Some(layer) = layer else {
      return self;
    };

    Self {
      resolved: if self.is_rescaled { self.resolved } else { layer },
      shown: layer,
      ..self
    }
  }
}
