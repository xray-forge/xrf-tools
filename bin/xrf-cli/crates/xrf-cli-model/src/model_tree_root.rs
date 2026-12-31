use std::path::{Path, PathBuf};

use xrf_gltf::GltfFormat;
use xrf_model_definition::ModelName;
use xrf_vfs::XrayRootProbe;

/// Root of the game data tree that a file of a model is in.
pub(crate) struct ModelTreeRoot;

impl ModelTreeRoot {
  /// Directory of every definition.
  const DEFINITIONS: &'static str = "definitions";
  /// Directory of every level, each of which may have models of its own.
  const LEVELS: &'static str = "levels";
  /// Directory of every texture.
  const TEXTURES: &'static str = "textures";

  /// Finds the root for `file`, a glTF file or an `.ltx`.
  pub(crate) fn find(file: &Path) -> Option<PathBuf> {
    Self::find_shown(file)
      .or_else(|| Self::find_likely(file))
      .or_else(|| XrayRootProbe::implied_root(file))
  }

  /// Finds the nearest root that directories show: the file is below its definitions, or below its models or levels
  /// when textures or definitions are beside them.
  pub(crate) fn find_shown(file: &Path) -> Option<PathBuf> {
    Self::find_by(file, |root, directory| {
      Self::is_named(directory, Self::DEFINITIONS)
        || [ModelName::DIRECTORY, Self::LEVELS]
          .iter()
          .any(|it| Self::is_named(directory, it))
          && [Self::TEXTURES, Self::DEFINITIONS]
            .iter()
            .any(|it| root.join(it).is_dir())
    })
  }

  /// Finds the root of a tree with models or levels alone. Only a glTF file tells it, since X-Ray keeps `.ltx` files in
  /// other directories of these names.
  fn find_likely(file: &Path) -> Option<PathBuf> {
    GltfFormat::find_by_path(file)?;

    [ModelName::DIRECTORY, Self::LEVELS]
      .iter()
      .find_map(|name| Self::find_by(file, |_, directory| Self::is_named(directory, name)))
  }

  /// Finds the nearest directory above `file` that `is_root` takes, given with the one in it that leads to the file.
  fn find_by(file: &Path, is_root: impl Fn(&Path, &Path) -> bool) -> Option<PathBuf> {
    file
      .ancestors()
      .skip(1)
      .filter_map(|directory| Some((directory.parent()?, directory)))
      .find(|(root, directory)| is_root(root, directory))
      .map(|(root, _)| root.to_path_buf())
  }

  fn is_named(directory: &Path, name: &str) -> bool {
    directory.file_name().is_some_and(|it| it.eq_ignore_ascii_case(name))
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_testing::GeneratedTree;

  use super::ModelTreeRoot;

  /// Fills a tree with `files` and finds the root for the first, below the directory of the tree.
  fn find(name: &str, files: &[&str]) -> Option<String> {
    let tree: PathBuf = GeneratedTree::fill_with(&format!("model_tree_root/{name}"), files, "").expect("a tree");
    let root: PathBuf = ModelTreeRoot::find(&tree.join(files[0]))?;

    Some(xrf_fs::format_portable_path(root.strip_prefix(&tree).ok()?))
  }

  #[test]
  fn finds_the_root_that_has_textures_or_definitions_too() {
    let texture: &str = "mod/textures/a.dds";
    let definition: &str = "mod/definitions/models/a.ltx";

    for (name, files) in [
      ("models", ["mod/models/a.glb", texture]),
      ("defined", ["mod/models/a.glb", definition]),
      ("nested", ["mod/models/props/models/a.glb", texture]),
      ("level", ["mod/levels/zaton/a.glb", texture]),
      ("level_meshes", ["mod/levels/zaton/meshes/a.glb", definition]),
      ("misplaced_text", ["mod/models/a.ltx", texture]),
    ] {
      assert_eq!(find(name, &files).as_deref(), Some("mod"), "{name}");
    }
  }

  #[test]
  fn finds_the_root_above_definitions() {
    for (name, file) in [
      ("text", "mod/definitions/models/a.ltx"),
      ("deep_text", "mod/Definitions/models/props/models/a.ltx"),
      ("stray_model", "mod/definitions/models/a.glb"),
    ] {
      assert_eq!(find(name, &[file]).as_deref(), Some("mod"), "{name}");
    }
  }

  #[test]
  fn finds_the_root_of_a_tree_with_models_or_levels_alone() {
    assert_eq!(find("bare", &["mod/models/props/a.glb"]).as_deref(), Some("mod"));
    assert_eq!(
      find("bare_level", &["mod/levels/zaton/meshes/a.gltf"]).as_deref(),
      Some("mod")
    );
  }

  #[test]
  fn takes_no_configs_of_x_ray_for_a_tree() {
    assert_eq!(
      find(
        "configs",
        &["game/configs/models/a.ltx", "game/meshes/a.ogf", "game/textures/a.dds"]
      )
      .as_deref(),
      Some("game")
    );
    assert_eq!(find("bare_configs", &["game/configs/models/a.ltx"]), None);
  }
}
