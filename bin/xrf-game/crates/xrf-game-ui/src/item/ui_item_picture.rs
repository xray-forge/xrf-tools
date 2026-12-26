/// Item's picture as a screen shows it, laid out by its size in inventory cells rather than its pixels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiItemPicture {
  /// Cells across and down.
  pub cells: [u32; 2],
  /// URI of its image; `None` while the host decodes it, when an outline is drawn.
  pub uri: Option<String>,
}
