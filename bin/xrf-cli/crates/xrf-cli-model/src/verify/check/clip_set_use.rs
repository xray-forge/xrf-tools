use xrf_collections::BTreeSet;
use xrf_definition::DefinitionEntry;

use crate::verify::model_definitions::ModelDefinitions;

/// Clip set that names a file, with what a check of the file needs.
pub(crate) struct ClipSetUse<'a> {
  pub(crate) name: &'a str,
  pub(crate) entry: &'a DefinitionEntry,
  /// Start of the name of each clip, which may be empty.
  pub(crate) prefix: &'a str,
  /// Keys a second.
  pub(crate) rate: f32,
}

impl<'a> ClipSetUse<'a> {
  /// Keys a second of a set that does not say.
  pub(crate) const DEFAULT_RATE: f32 = 30.0;

  pub(crate) fn new(name: &'a str, entry: &'a DefinitionEntry) -> Self {
    Self {
      name,
      entry,
      prefix: ModelDefinitions::get_text(entry, "prefix").unwrap_or_default(),
      // The schema refuses one that is no number above zero.
      rate: ModelDefinitions::get_text(entry, "rate")
        .and_then(|it| it.parse().ok())
        .filter(|it| *it > 0.0)
        .unwrap_or(Self::DEFAULT_RATE),
    }
  }

  /// Returns the names of the clips that the set says something of, without its prefix.
  pub(crate) fn list_clips(&self) -> Vec<&'a str> {
    self.entry.list_names("clips")
  }

  /// Returns the names in the field `name` of the set and of its clips.
  pub(crate) fn collect_field(&self, name: &str) -> BTreeSet<&'a str> {
    std::iter::once(String::from(name))
      .chain(self.list_clips().into_iter().map(|it| format!("clips.{it}.{name}")))
      .filter_map(|it| ModelDefinitions::get_text(self.entry, &it))
      .collect()
  }
}
