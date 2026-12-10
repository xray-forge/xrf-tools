use std::io::{Result as IoResult, Write};
use std::path::{Path, PathBuf};

use crate::generated_resources::GeneratedResources;

/// A directory of generated files, for a test or a bench that needs a whole tree: a project, an installation.
pub struct GeneratedTree {
  root: PathBuf,
}

impl GeneratedTree {
  /// The empty tree at the generated resource `resource`, cleared of an earlier one.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the old directory cannot be removed or the new one made.
  pub fn create(resource: &str) -> IoResult<Self> {
    Ok(Self {
      root: GeneratedResources::create_dir(resource)?,
    })
  }

  /// The tree's absolute path.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Writes one file of the tree, with the directories above it, and answers its path. `relative` is separated by `\` or
  /// `/`, so a logical path serves as it is.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory or the file cannot be written.
  pub fn write<C: AsRef<[u8]>>(&self, relative: &str, contents: C) -> IoResult<PathBuf> {
    let path: PathBuf = self.root.join(relative.replace('\\', "/"));

    GeneratedResources::overwrite_path(&path)?.write_all(contents.as_ref())?;

    Ok(path)
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::io::Result as IoResult;

  use super::GeneratedTree;

  #[test]
  fn writes_below_its_root_and_clears_an_earlier_tree() -> IoResult<()> {
    let tree: GeneratedTree = GeneratedTree::create("generated_tree/written")?;

    assert_eq!(
      tree.write("configs\\weapons\\w_ak.ltx", "[wpn_ak]\n")?,
      tree.get_root().join("configs").join("weapons").join("w_ak.ltx")
    );
    assert_eq!(
      fs::read_to_string(tree.get_root().join("configs/weapons/w_ak.ltx"))?,
      "[wpn_ak]\n"
    );

    let tree: GeneratedTree = GeneratedTree::create("generated_tree/written")?;

    assert_eq!(fs::read_dir(tree.get_root())?.count(), 0);

    Ok(())
  }
}
