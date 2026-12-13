use crate::saves::ui_saves_thumbnail::UiSavesThumbnail;

/// A save the saves window lists: its name, a line of what its front says, whether it reads, which a load needs, and
/// its thumbnail when it has one that read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiSavesRow {
  pub name: String,
  /// Its level, time of day and age, or why its front does not read.
  pub detail: String,
  pub is_readable: bool,
  pub thumbnail: Option<UiSavesThumbnail>,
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

  /// Shows `thumbnail` beside the row.
  pub fn with_thumbnail(mut self, thumbnail: UiSavesThumbnail) -> Self {
    self.thumbnail = Some(thumbnail);
    self
  }
}
