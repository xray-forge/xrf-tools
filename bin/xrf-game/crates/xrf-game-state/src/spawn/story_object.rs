use xrf_game_config::ConfigFile;
use xrf_game_objects::StoryId;

/// Section of custom data that names its object for scripts.
pub struct StoryObject;

impl StoryObject {
  /// Name of the section.
  pub const SECTION: &'static str = "story_object";

  /// Key of the name in [`Self::SECTION`], and in the config section of an object whose custom data names none.
  pub(crate) const KEY: &'static str = "story_id";

  /// Returns the story id that `custom_data` gives; `None` without the section or a name in it.
  pub fn read_story_id(custom_data: &ConfigFile) -> Option<StoryId> {
    custom_data
      .get_ltx()
      .section(Self::SECTION)?
      .get(Self::KEY)
      .and_then(Self::create_story_id)
  }

  /// Creates the story id written as `text`; `None` for a blank one.
  pub(crate) fn create_story_id(text: &str) -> Option<StoryId> {
    Some(text.trim()).filter(|name| !name.is_empty()).map(StoryId::new)
  }
}
