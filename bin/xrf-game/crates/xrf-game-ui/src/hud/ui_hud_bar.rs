/// Condition bar of the HUD, such as health or stamina, like the progress bars of X-Ray's `CUIHudStatesWnd`.
#[derive(Clone, Debug, PartialEq)]
pub struct UiHudBar {
  pub name: String,
  /// Filled share, from 0 to 1.
  pub share: f32,
  /// Unmultiplied RGBA colour of the filled part.
  pub color: [u8; 4],
  /// Warning painted beside the bar, such as bleeding.
  pub mark: Option<String>,
}
