/// A save the saves window lists: its name, a line of what its front says, whether it reads, which a load needs, and
/// the URI its thumbnail is shown by, as egui's image loaders take it, when it has one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiSavesRow {
  pub name: String,
  /// Its level, time of day and age, or why its front does not read.
  pub detail: String,
  pub is_readable: bool,
  pub thumbnail: Option<String>,
}

impl UiSavesRow {
  /// Creates the row of save `name`, described by `detail`, loadable when `is_readable`, with no thumbnail.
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
