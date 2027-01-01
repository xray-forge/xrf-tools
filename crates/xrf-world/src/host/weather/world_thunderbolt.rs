/// Bolt of a collection, as `SThunderboltDesc` loads it, without what the renderer draws it with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldThunderbolt {
  /// Index of what it is drawn with, in [`xrf_renderer_contract::RenderLightningAssets::bolts`].
  pub drawn: usize,
  /// Index of its `color_anim` in [`crate::WorldThunderbolts::animators`], or `None` when the library lacks it, which
  /// flashes black.
  pub color: Option<usize>,
  /// Opacity of both glows, multiplied by the strike's phase: the top one's, as in `dxThunderboltRender`.
  pub opacity: f32,
  /// Width and height of the glow at the bolt's top as shares of the bolt's length, each a radius.
  pub top_radius: [f32; 2],
  /// The same of the glow at the bolt's middle.
  pub center_radius: [f32; 2],
}
