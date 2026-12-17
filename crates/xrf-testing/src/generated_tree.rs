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

  /// A cleared tree holding `files`, each a relative path and its contents, and answers its root.
  ///
  /// # Errors
  ///
  /// As [`Self::create`] and [`Self::write`].
  pub fn fill<C: AsRef<[u8]>>(resource: &str, files: &[(&str, C)]) -> IoResult<PathBuf> {
    let tree: Self = Self::create(resource)?;

    for (relative, contents) in files {
      tree.write(relative, contents)?;
    }

    Ok(tree.root)
  }

  /// A cleared tree of `files` that all hold `contents`, for a test of where files are rather than what they say, and
  /// answers its root.
  ///
  /// # Errors
  ///
  /// As [`Self::create`] and [`Self::write`].
  pub fn fill_with<C: AsRef<[u8]>>(resource: &str, files: &[&str], contents: C) -> IoResult<PathBuf> {
    let tree: Self = Self::create(resource)?;

    for relative in files {
      tree.write(relative, &contents)?;
    }

    Ok(tree.root)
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
