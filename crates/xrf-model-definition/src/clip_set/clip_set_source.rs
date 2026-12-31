use xrf_collections::BTreeMap;
use xrf_definition::DefinitionEntry;

use crate::clip_set::clip_definition::ClipDefinition;
use crate::clip_set::clip_set_definition::ClipSetDefinition;

/// Playback settings of the clips of a glTF file, read from the definition of a set.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipSetSource {
  /// Name of the set, empty for the clips of a file that no set describes.
  pub name: String,
  /// Path of the glTF file from the root of the game data.
  pub path: String,
  /// Start of the name of each clip in the glTF file. A clip whose name starts otherwise is of another set.
  pub prefix: String,
  /// Longer prefixes of other sets of the same file, whose clips are not of this one.
  pub(crate) inner_prefixes: Vec<String>,
  /// Keys a second.
  pub rate: f32,
  /// Settings of a clip of which the set says nothing.
  shared: ClipDefinition,
  /// Clips that differ, by their names without the prefix.
  clips: BTreeMap<String, ClipDefinition>,
}

impl ClipSetSource {
  /// Creates the source of every clip of the file at `path`, which no set describes.
  pub fn undescribed(path: &str) -> Self {
    Self {
      name: String::new(),
      path: String::from(path),
      prefix: String::new(),
      inner_prefixes: Vec::new(),
      rate: ClipSetDefinition::DEFAULT_RATE,
      shared: ClipDefinition::default(),
      clips: BTreeMap::new(),
    }
  }

  /// Reads the set `name`, or `None` for one that names no file. Which clips are of other sets is not known yet.
  pub(crate) fn read(name: &str, entry: &DefinitionEntry) -> Option<Self> {
    let shared: ClipDefinition = ClipDefinition::read_shared(entry);

    Some(Self {
      name: String::from(name),
      path: String::from(entry.get_text("source")?),
      prefix: entry.get_text("prefix").map(String::from).unwrap_or_default(),
      inner_prefixes: Vec::new(),
      rate: ClipSetDefinition::read_rate(entry),
      clips: entry
        .list_names(ClipSetDefinition::CLIPS)
        .into_iter()
        .map(|it| (String::from(it), shared.read_clip(entry, it)))
        .collect(),
      shared,
    })
  }

  /// Returns how the clip that the file calls `written` plays, by its name without the prefix. It is `None` for a clip
  /// of another set.
  pub fn find_clip(&self, written: &str) -> Option<ClipDefinition> {
    let name: &str = written.strip_prefix(&self.prefix)?;

    if self.inner_prefixes.iter().any(|it| written.starts_with(it)) {
      return None;
    }

    Some(ClipDefinition {
      name: String::from(name),
      // A definition writes every name in lower case.
      ..self.clips.get(&name.to_lowercase()).unwrap_or(&self.shared).clone()
    })
  }
}
