/// An item's picture as a screen shows it: its size in inventory grid cells, which a screen lays it out by whatever the
/// pixels behind it, and the image URI it is drawn from while its host has one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiItemPicture {
  /// Cells across and down.
  pub cells: [u32; 2],
  /// `None` while the host decodes it, drawn as an outline of its size.
  pub uri: Option<String>,
}
