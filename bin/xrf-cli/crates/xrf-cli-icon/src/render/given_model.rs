use std::path::{Path, PathBuf};
use std::sync::Arc;

use xray_ogf::OgfFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_gltf::GltfFormat;
use xrf_icon_renderer::{ModelFiles, SceneModel};
use xrf_model_gltf_import::ModelTreeRoot;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoot, XrayRoots, XrayVfsHost};

/// Model that a command is given as a file, with the files it is drawn with.
pub(crate) struct GivenModel {
  pub(crate) scene: SceneModel,
  pub(crate) files: ModelFiles,
}

impl GivenModel {
  /// Reads the model at `source`, a glTF file by its extension, else an `.ogf`, with `gamedata` as
  /// [`Self::list_roots`] places it.
  ///
  /// # Errors
  ///
  /// Returns an error when a root does not open or the model does not read.
  pub(crate) fn read(source: &Path, gamedata: Option<XrayRoot>) -> XrfResult<Self> {
    let place: PathBuf = xrf_fs::resolve_absolute_path(source)?;
    let root: Option<PathBuf> = Self::find_root(&place);
    let vfs: XrayVfsHost = XrayVfsHost::default();

    // A directory of no tree may hold any number of files that have nothing to do with the model.
    if let Some(root) = root.as_deref().filter(|_| ModelTreeRoot::find(&place).is_none()) {
      vfs.mount_unlisted(root)?;
    }

    let files: ModelFiles = ModelFiles::open(Arc::new(vfs), Self::list_roots(&place, root.clone(), gamedata))?;

    let scene: SceneModel = if GltfFormat::find_by_path(source).is_some() {
      let root: PathBuf = root.ok_or_else(|| XrfError::invalid(format!("'{}' is no file", format_path(source))))?;
      let path: &Path = place
        .strip_prefix(&root)
        .map_err(|_| XrfError::internal("A model is outside its own root"))?;

      SceneModel::read_gltf(&XrayLogicalPath::new(&xrf_fs::format_portable_path(path))?, &files)?
    } else {
      SceneModel::of_file(
        &format_path(source).to_string(),
        &OgfFile::read_from_path(&source)?,
        files.get_search(),
        files.get_roots(),
      )
    };

    Ok(Self { scene, files })
  }

  /// Lists where the textures of the model at `source` are looked up, first to last: its own `root`, `gamedata` and the
  /// installation around it.
  fn list_roots(source: &Path, root: Option<PathBuf>, gamedata: Option<XrayRoot>) -> XrayRoots {
    let installation: Option<PathBuf> = XrayRoots::default()
      .centred_on(Some(source))
      .list_installations()
      .into_iter()
      .next();

    XrayRoots::new(
      root
        .map(|it| XrayRoot::new(it, XrayMountMode::Directory))
        .into_iter()
        .chain(gamedata)
        .chain(installation.map(|it| XrayRoot::new(it, XrayMountMode::Installation))),
    )
  }

  /// Finds the root of the tree that the model at `source` is in. A glTF file outside any tree has its directory for
  /// one, since it names its own files by their places there.
  fn find_root(source: &Path) -> Option<PathBuf> {
    ModelTreeRoot::find(source).or_else(|| {
      GltfFormat::find_by_path(source)?;

      source.parent().map(Path::to_path_buf)
    })
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_error::XrfResult;
  use xrf_gltf::GltfFormat;
  use xrf_model_gltf_import::fixtures::GltfPartFixture;
  use xrf_testing::{GeneratedResources, GeneratedTree};
  use xrf_vfs::{XrayMountMode, XrayRoot};

  use super::GivenModel;

  #[test]
  fn looks_textures_up_around_the_model_then_where_told_then_in_the_installation() {
    let tree: PathBuf = GeneratedTree::fill_with(
      "given_model_roots",
      &["fsgame.ltx", "mod/meshes/a.ogf", "mod/models/a.glb", "bare/a.ogf"],
      "",
    )
    .expect("a tree");
    let list = |file: &str| -> Vec<PathBuf> {
      let source: PathBuf = tree.join(file);

      GivenModel::list_roots(
        &source,
        GivenModel::find_root(&source),
        Some(XrayRoot::new(PathBuf::from("told"), XrayMountMode::Directory)),
      )
      .roots
      .into_iter()
      .map(|root| root.path)
      .collect()
    };
    let expected: [PathBuf; 3] = [tree.join("mod"), PathBuf::from("told"), tree.clone()];

    assert_eq!(list("mod/meshes/a.ogf"), expected);
    assert_eq!(list("mod/models/a.glb"), expected);
    assert_eq!(list("bare/a.ogf"), expected[1..]);
  }

  #[test]
  fn reads_a_gltf_model_by_a_path_that_goes_up() -> XrfResult {
    let root: PathBuf = GeneratedResources::create_dir("given_model_path")?;

    xrf_fs::create_dir_all(root.join("models/props"))?;
    xrf_fs::write(
      root.join("models/plank.glb"),
      GltfPartFixture::default().write(GltfFormat::Binary, "plank")?.bytes,
    )?;

    let model: GivenModel = GivenModel::read(&root.join("models/props/../plank.glb"), None)?;

    assert_eq!(model.scene.package.description.submeshes.len(), 1);

    Ok(())
  }

  #[test]
  fn reads_a_model_outside_any_tree_without_the_files_around_it() -> XrfResult {
    let root: PathBuf = GeneratedResources::create_dir("given_model_alone")?;

    xrf_fs::create_dir_all(root.join("textures/props"))?;
    xrf_fs::write(root.join("textures/props/wood.dds"), "")?;
    xrf_fs::write(
      root.join("Plank.glb"),
      GltfPartFixture::default().write(GltfFormat::Binary, "plank")?.bytes,
    )?;

    let model: GivenModel = GivenModel::read(&root.join("Plank.glb"), None)?;

    assert_eq!(model.scene.package.description.submeshes.len(), 1);
    assert!(model.files.get_search().find("textures\\props\\wood.dds")?.is_some());
    assert!(model.files.get_search().list_entries().is_empty());

    Ok(())
  }
}
