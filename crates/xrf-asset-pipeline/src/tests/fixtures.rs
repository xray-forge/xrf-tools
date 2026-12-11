use std::fs;
use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearch, XraySearchPlan};

/// A test's own directory, emptied, holding the gamedata, the rawdata and the compiled gamedata side by side.
pub(super) struct Trees {
  pub(super) gamedata: PathBuf,
  pub(super) rawdata: PathBuf,
  pub(super) compiled: PathBuf,
}

impl Trees {
  /// The trees of the test `name` in `file`, the gamedata holding a config, a texture and a nameless level file.
  pub(super) fn new(file: &str, name: &str) -> XrfResult<Self> {
    let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file, name))?;
    let trees: Self = Self {
      gamedata: root.join("gamedata"),
      rawdata: root.join("rawdata"),
      compiled: root.join("compiled"),
    };

    for (path, text) in [
      ("configs/system.ltx", "[system]"),
      ("textures/wpn/ak74.dds", "pixels"),
      ("levels/l01/level", "geometry"),
    ] {
      Self::write(&trees.gamedata, path, text)?;
    }

    Ok(trees)
  }

  pub(super) fn write(root: &Path, path: &str, text: &str) -> XrfResult {
    let file: PathBuf = root.join(path);

    fs::create_dir_all(file.parent().expect("a directory"))?;
    fs::write(file, text)?;

    Ok(())
  }

  pub(super) fn search(root: &Path) -> XrfResult<XraySearch> {
    XraySearchPlan::new()
      .with_root_mode("tree", root, XrayMountMode::Directory)?
      .open()
  }

  pub(super) fn path(path: &str) -> XrayLogicalPath {
    XrayLogicalPath::new(path).expect("a path of the test's own")
  }
}
