use xrf_collections::{BTreeSet, HashSet};
use xrf_error::XrfResult;
use xrf_gltf::{Document, GltfFile, Node};
use xrf_model_definition::HitShapeKind;

use crate::model_file::ModelFile;

/// glTF file with its bones found.
pub(crate) struct CheckedModel<'a> {
  pub(crate) source: &'a ModelFile,
  pub(crate) file: GltfFile,
  /// Nodes that a skin lists as its bones, by index.
  bones: HashSet<usize>,
}

impl<'a> CheckedModel<'a> {
  /// Reads the file `source`.
  ///
  /// # Errors
  ///
  /// Returns an error when it does not read.
  pub(crate) fn read(source: &'a ModelFile) -> XrfResult<Self> {
    let file: GltfFile = GltfFile::read(&source.read()?, |it| source.read_beside(it))?;
    let document: &Document = file.get_document();

    Ok(Self {
      source,
      bones: document
        .skins()
        .flat_map(|it| it.joints().map(|it| it.index()).collect::<Vec<usize>>())
        .collect(),
      file,
    })
  }

  pub(crate) fn get_document(&self) -> &Document {
    self.file.get_document()
  }

  /// Returns the name of a node as messages show it.
  pub(crate) fn get_name<'n>(node: &Node<'n>) -> &'n str {
    node.name().unwrap_or("a node without a name")
  }

  pub(crate) fn is_bone(&self, node: &Node<'_>) -> bool {
    self.bones.contains(&node.index())
  }

  /// Returns the names of the bones that a hit shape is on.
  pub(crate) fn list_struck_bones(&self) -> BTreeSet<&str> {
    self
      .get_document()
      .nodes()
      .filter(|it| {
        self.is_bone(it)
          && it.children().any(|it| {
            it.mesh().is_some()
              && it.name().is_some_and(|it| it.starts_with(HitShapeKind::PREFIX))
              && !self.is_bone(&it)
          })
      })
      .filter_map(|it| it.name())
      .collect()
  }

  /// Returns the names of the bones.
  pub(crate) fn list_bones(&self) -> BTreeSet<&str> {
    self
      .get_document()
      .nodes()
      .filter(|it| self.is_bone(it))
      .filter_map(|it| it.name())
      .collect()
  }
}
