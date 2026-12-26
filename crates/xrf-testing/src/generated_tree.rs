use std::io::{Result as IoResult, Write};
use std::path::{Path, PathBuf};

use crate::generated_resources::GeneratedResources;

/// Directory of generated files, for a test or bench that needs a whole tree.
pub struct GeneratedTree {
  root: PathBuf,
}

impl GeneratedTree {
  /// Creates an empty tree at the generated resource `resource`, clearing an earlier one.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the old directory cannot be removed or the new one created.
  pub fn create(resource: &str) -> IoResult<Self> {
    Ok(Self {
      root: GeneratedResources::create_dir(resource)?,
    })
  }

  /// Creates a cleared tree of `files`, each a relative path and its contents, and returns its root.
  ///
  /// # Errors
  ///
  /// Fails as [`Self::create`] and [`Self::write`] do.
  pub fn fill<C: AsRef<[u8]>>(resource: &str, files: &[(&str, C)]) -> IoResult<PathBuf> {
    let tree: Self = Self::create(resource)?;

    for (relative, contents) in files {
      tree.write(relative, contents)?;
    }

    Ok(tree.root)
  }

  /// Creates a cleared tree of `files` that all hold `contents`, and returns its root.
  ///
  /// # Errors
  ///
  /// Fails as [`Self::create`] and [`Self::write`] do.
  pub fn fill_with<C: AsRef<[u8]>>(resource: &str, files: &[&str], contents: C) -> IoResult<PathBuf> {
    let tree: Self = Self::create(resource)?;

    for relative in files {
      tree.write(relative, &contents)?;
    }

    Ok(tree.root)
  }

  /// Returns the tree's absolute path.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Writes one file with its parent directories and returns its path; `relative` is separated by `\` or `/`.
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
  use std::io::Result as IoResult;
  use std::path::PathBuf;

  use super::GeneratedTree;

  #[test]
  fn writes_below_its_root_and_clears_an_earlier_tree() -> IoResult<()> {
    let tree: GeneratedTree = GeneratedTree::create("generated_tree/written")?;

    assert_eq!(
      tree.write("configs\\weapons\\w_ak.ltx", "[wpn_ak]\n")?,
      tree.get_root().join("configs").join("weapons").join("w_ak.ltx")
    );
    assert_eq!(
      xrf_fs::read_to_string(tree.get_root().join("configs/weapons/w_ak.ltx"))?,
      "[wpn_ak]\n"
    );

    let tree: GeneratedTree = GeneratedTree::create("generated_tree/written")?;

    assert_eq!(xrf_fs::read_dir(tree.get_root())?.count(), 0);

    Ok(())
  }

  #[test]
  fn fills_a_tree_anew_with_each_file_and_its_contents() -> IoResult<()> {
    GeneratedTree::fill("generated_tree/filled", &[("leftover.txt", "x")])?;

    let root: PathBuf = GeneratedTree::fill(
      "generated_tree/filled",
      &[
        ("fsgame.ltx", b"alias".as_slice()),
        ("gamedata\\configs\\system.ltx", &[0xEF, 0xBB]),
      ],
    )?;

    assert_eq!(xrf_fs::read(root.join("fsgame.ltx"))?, b"alias");
    assert_eq!(xrf_fs::read(root.join("gamedata/configs/system.ltx"))?, [0xEF, 0xBB]);
    assert!(
      !root.join("leftover.txt").exists(),
      "an earlier tree's files are cleared"
    );

    Ok(())
  }

  #[test]
  fn fills_a_tree_with_files_that_hold_the_same() -> IoResult<()> {
    let root: PathBuf = GeneratedTree::fill_with("generated_tree/alike", &["a.ogf", "meshes/b.ogf"], "payload")?;

    assert_eq!(xrf_fs::read_to_string(root.join("a.ogf"))?, "payload");
    assert_eq!(xrf_fs::read_to_string(root.join("meshes/b.ogf"))?, "payload");

    Ok(())
  }
}
