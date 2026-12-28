use xray_editable_object::EditableObjectFile;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{FileSource, HostRelativePath};

use crate::scene::level_scene_object_file::LevelSceneObjectFile;

/// Library objects a scene names, taken from memory first (a decompile's own), else read once from the objects source.
///
/// The reference `levels\labx8\labx8_sector_0` is the file `levels/labx8/labx8_sector_0.object`.
pub(crate) struct LevelBuildLibrary<'a> {
  source: Option<&'a dyn FileSource>,
  held: HashMap<&'a str, &'a EditableObjectFile>,
  objects: HashMap<String, EditableObjectFile>,
}

impl<'a> LevelBuildLibrary<'a> {
  pub(crate) fn new(source: Option<&'a dyn FileSource>, held: &'a [LevelSceneObjectFile]) -> Self {
    Self {
      source,
      held: held
        .iter()
        .map(|held| (held.reference.as_str(), &held.object))
        .collect(),
      objects: HashMap::new(),
    }
  }

  /// Reads every object of `references` that is not held or read yet.
  ///
  /// # Errors
  ///
  /// Returns an error when a reference names no file below a root, or its object is missing or does not read.
  pub(crate) fn load<'r>(&mut self, references: impl IntoIterator<Item = &'r str>) -> XrfResult {
    for reference in references {
      if self.held.contains_key(reference) || self.objects.contains_key(reference) {
        continue;
      }

      let source: &dyn FileSource = self
        .source
        .ok_or_else(|| XrfError::invalid("A build names no objects root"))?;
      let path: HostRelativePath = LevelSceneObjectFile::get_relative_path(reference)?;
      let unread = |reason: String| {
        XrfError::invalid(format!(
          "Library object '{reference}' was not read from {}: {reason}",
          source.describe()
        ))
      };
      let bytes: Vec<u8> = source
        .read(&path)?
        .ok_or_else(|| unread(String::from("no such file")))?;
      let object: EditableObjectFile =
        EditableObjectFile::read_from_bytes(bytes).map_err(|error| unread(error.to_string()))?;

      self.objects.insert(reference.to_owned(), object);
    }

    Ok(())
  }

  /// Returns the object of `reference` if it is held or [`Self::load`] read it.
  pub(crate) fn get(&self, reference: &str) -> Option<&EditableObjectFile> {
    self
      .held
      .get(reference)
      .copied()
      .or_else(|| self.objects.get(reference))
  }
}
