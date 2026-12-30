use xrf_collections::{BTreeSet, HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_gltf::{Document, GltfFile, Node};

use crate::model_file::ModelFile;

/// glTF file with its nodes placed in their tree.
pub(crate) struct CheckedModel<'a> {
  pub(crate) source: &'a ModelFile,
  pub(crate) file: GltfFile,
  /// Parent of each node that has one, by index.
  parents: HashMap<usize, usize>,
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
      parents: document
        .nodes()
        .flat_map(|parent| {
          parent
            .children()
            .map(|child| (child.index(), parent.index()))
            .collect::<Vec<(usize, usize)>>()
        })
        .collect(),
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

  /// Returns the bone that `node` is directly under.
  pub(crate) fn find_bone_above(&self, node: &Node<'_>) -> Option<Node<'_>> {
    let parent: usize = *self.parents.get(&node.index())?;

    self.bones.contains(&parent).then(|| self.get_node(parent)).flatten()
  }

  /// Returns the node without a parent that `node` is in the tree of.
  pub(crate) fn find_top(&self, node: &Node<'_>) -> Option<Node<'_>> {
    let mut index: usize = node.index();

    // As many steps as there are nodes, lest a file whose nodes go round never ends.
    for _ in 0..self.parents.len() {
      match self.parents.get(&index) {
        Some(parent) => index = *parent,
        None => break,
      }
    }

    self.get_node(index)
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

  fn get_node(&self, index: usize) -> Option<Node<'_>> {
    self.get_document().nodes().nth(index)
  }
}
