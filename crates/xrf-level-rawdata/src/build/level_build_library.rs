use std::path::{Path, PathBuf};

use xrf_collections::HashMap;
use xrf_editable_object::EditableObjectFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::scene::level_scene_object_file::LevelSceneObjectFile;

/// The library objects a scene names: those held in memory (a decompile's own), else read once from the first objects
/// root (`$objects$`) holding them, `levels\labx8\labx8_sector_0` as `<root>/levels/labx8/labx8_sector_0.object`.
///
/// A decompiled scene's own objects and the library objects it names, such as GSC's detail objects, may stand in
/// different roots.
pub(crate) struct LevelBuildLibrary<'a> {
  roots: Vec<PathBuf>,
  held: HashMap<&'a str, &'a EditableObjectFile>,
  objects: HashMap<String, EditableObjectFile>,
}

impl<'a> LevelBuildLibrary<'a> {
  pub(crate) fn new(roots: &[PathBuf], held: &'a [LevelSceneObjectFile]) -> Self {
    Self {
      roots: roots.to_vec(),
      held: held
        .iter()
        .map(|held| (held.reference.as_str(), &held.object))
        .collect(),
      objects: HashMap::new(),
    }
  }

  /// Reads every object of `references` the library neither holds nor has read yet.
  ///
  /// # Errors
  ///
  /// Returns an error naming a reference that names no file below a root, or whose object no root holds or does not
  /// read.
  pub(crate) fn load<'r>(&mut self, references: impl IntoIterator<Item = &'r str>) -> XrfResult {
    for reference in references {
      if self.held.contains_key(reference) || self.objects.contains_key(reference) {
        continue;
      }

      let candidates: Vec<PathBuf> = self
        .roots
        .iter()
        .map(|root| LevelSceneObjectFile::get_reference_path(root, reference))
        .collect::<XrfResult<_>>()?;
      let path: &Path = candidates
        .iter()
        .find(|path| path.is_file())
        .or(candidates.first())
        .ok_or_else(|| XrfError::invalid("A build names no objects root"))?;
      let object: EditableObjectFile = EditableObjectFile::read_from_path(&path).map_err(|error| {
        XrfError::invalid(format!(
          "Library object '{reference}' was not read from {}: {error}",
          format_path(&path)
        ))
      })?;

      self.objects.insert(reference.to_owned(), object);
    }

    Ok(())
  }

  /// Every object the library holds or has read, by its reference.
  pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, &EditableObjectFile)> {
    self.held.iter().map(|(reference, object)| (*reference, *object)).chain(
      self
        .objects
        .iter()
        .map(|(reference, object)| (reference.as_str(), object)),
    )
  }

  /// The object of `reference`, held or once [`Self::load`] read it.
  pub(crate) fn get(&self, reference: &str) -> Option<&EditableObjectFile> {
    self
      .held
      .get(reference)
      .copied()
      .or_else(|| self.objects.get(reference))
  }
}
