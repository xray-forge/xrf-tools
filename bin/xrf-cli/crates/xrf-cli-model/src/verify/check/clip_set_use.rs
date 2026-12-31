use xrf_collections::BTreeSet;
use xrf_definition::DefinitionEntry;
use xrf_model_definition::ClipSetDefinition;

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
  pub(crate) fn new(name: &'a str, entry: &'a DefinitionEntry) -> Self {
    Self {
      name,
      entry,
      prefix: entry.get_text("prefix").unwrap_or_default(),
      rate: ClipSetDefinition::read_rate(entry),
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
      .filter_map(|it| self.entry.get_text(&it))
      .collect()
  }
}
