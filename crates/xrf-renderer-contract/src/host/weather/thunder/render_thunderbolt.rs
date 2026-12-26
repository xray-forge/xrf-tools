use crate::host::weather::thunder::render_thunderbolt_gradient::RenderThunderboltGradient;

/// Bolt of a collection, as `SThunderboltDesc` loads it.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderThunderbolt {
  /// Index of its model in the thunder's models, or `None` when the model could not be read, which draws nothing.
  pub model: Option<usize>,
  /// Index of its `color_anim` in the thunder's animators, or `None` when the library lacks it, which flashes black.
  pub color: Option<usize>,
  pub top: RenderThunderboltGradient,
  pub center: RenderThunderboltGradient,
}
