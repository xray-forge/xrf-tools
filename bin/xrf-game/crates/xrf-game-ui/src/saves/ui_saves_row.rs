/// Save in the saves window: its name, a detail line, whether it can be read and loaded, and its thumbnail's URI, if
/// any, for egui's image loaders.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiSavesRow {
  pub name: String,
  /// Level, time of day and age of the save, or the reason its header cannot be read.
  pub detail: String,
  pub is_readable: bool,
  pub thumbnail: Option<String>,
}

impl UiSavesRow {
  /// Creates the row of save `name` with `detail` and no thumbnail, loadable when `is_readable`.
  pub fn new(name: impl Into<String>, detail: impl Into<String>, is_readable: bool) -> Self {
    Self {
      name: name.into(),
      detail: detail.into(),
      is_readable,
      thumbnail: None,
    }
  }

  /// Shows the image at `uri` as the row's thumbnail.
  pub fn with_thumbnail(mut self, uri: impl Into<String>) -> Self {
    self.thumbnail = Some(uri.into());
    self
  }
}
