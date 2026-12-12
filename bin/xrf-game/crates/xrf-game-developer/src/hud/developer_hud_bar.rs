/// One condition bar of the HUD, as `CUIHudStatesWnd`'s progress bars show health and stamina: a name, how full it
/// is and its colour, with a mark beside it such as bleeding.
#[derive(Clone, Debug, PartialEq)]
pub struct DeveloperHudBar {
  pub name: String,
  /// How full, from 0 to 1.
  pub share: f32,
  /// Unmultiplied RGBA colour of the filled part.
  pub color: [u8; 4],
  /// A warning painted beside the bar; `None` for none.
  pub mark: Option<String>,
}
