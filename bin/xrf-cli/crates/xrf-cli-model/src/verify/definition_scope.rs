use std::path::Path;

use xrf_collections::BTreeSet;
use xrf_definition::DefinitionKey;

use crate::model_tree::ModelTree;
use crate::verify::model_definitions::ModelDefinitions;

/// Definitions that a check is of: those in the input, and those that tell of its glTF files from elsewhere in its
/// tree. Files go by their place in the tree, and those of a further root, whose faults are not the input's, by their
/// whole path.
pub(crate) struct DefinitionScope<'a> {
  /// The input as a place in its tree, in lower case. Empty for the whole tree.
  input: String,
  /// Definitions that tell of a glTF file of the input.
  keys: BTreeSet<DefinitionKey>,
  /// Files with a line of one of those.
  files: BTreeSet<&'a str>,
}

impl<'a> DefinitionScope<'a> {
  pub(crate) fn new(tree: &ModelTree, definitions: &'a ModelDefinitions) -> Self {
    let keys: BTreeSet<DefinitionKey> = definitions.list_describing(&tree.files);

    Self {
      input: tree.scope.to_lowercase(),
      files: definitions.list_files_of(&keys),
      keys,
    }
  }

  /// Returns whether a line of the definition `key` in `file` is of the check.
  pub(crate) fn covers(&self, key: &DefinitionKey, file: &str) -> bool {
    Self::is_in_tree(file) && (self.is_in_input(file) || self.keys.contains(key))
  }

  /// Returns whether a line of `file` is of the check.
  pub(crate) fn covers_file(&self, file: &str) -> bool {
    Self::is_in_tree(file) && (self.is_in_input(file) || self.files.contains(file))
  }

  /// Returns whether `file` is in the tree of the input and not in a further root.
  pub(crate) fn is_in_tree(file: &str) -> bool {
    !Path::new(file).is_absolute()
  }

  fn is_in_input(&self, file: &str) -> bool {
    Path::new(&file.to_lowercase()).starts_with(&self.input)
  }
}
