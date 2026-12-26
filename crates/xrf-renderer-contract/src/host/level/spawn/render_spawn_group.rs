use crate::host::level::spawn::render_spawn_category::RenderSpawnCategory;

/// Visibility group of a spawned object: its category, whether a new game releases it, and whether a detector must
/// reveal it.
///
/// A view hides a group when it hides any of the three.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RenderSpawnGroup {
  pub category: RenderSpawnCategory,
  pub is_released: bool,
  pub is_detector_hidden: bool,
}

impl RenderSpawnGroup {
  /// Returns every group once.
  pub fn list_all() -> impl Iterator<Item = Self> {
    RenderSpawnCategory::ALL.into_iter().flat_map(|category| {
      [false, true].into_iter().flat_map(move |is_released| {
        [false, true].into_iter().map(move |is_detector_hidden| Self {
          category,
          is_released,
          is_detector_hidden,
        })
      })
    })
  }

  /// Returns the group's number from 1, by which a scene marks hidden groups.
  ///
  /// It is the category's number, plus 4 for released objects and 8 for detector-hidden ones.
  pub const fn get_index(self) -> u32 {
    let category: u32 = match self.category {
      RenderSpawnCategory::Props => 1,
      RenderSpawnCategory::Items => 2,
      RenderSpawnCategory::Weapons => 3,
      RenderSpawnCategory::Lamps => 4,
    };

    category + if self.is_released { 4 } else { 0 } + if self.is_detector_hidden { 8 } else { 0 }
  }
}

impl From<RenderSpawnCategory> for RenderSpawnGroup {
  /// Returns the group of a category's objects that a new game keeps and that are always visible.
  fn from(category: RenderSpawnCategory) -> Self {
    Self {
      category,
      is_released: false,
      is_detector_hidden: false,
    }
  }
}
