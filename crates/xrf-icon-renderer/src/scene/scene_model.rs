use xrf_error::{XrfError, XrfResult};
use xrf_material::{XraySurfaceDescriptor, XraySurfaceResolver, XrayTextureScope};
use xrf_math::Sphere;
use xrf_ogf::OgfFile;
use xrf_vfs::{XrayLogicalPath, XrayRoots, XraySearch};
use xrf_visual::{
  VisualBone, VisualDependencies, VisualExtent, VisualMotions, VisualPackage, VisualPacker, VisualRestPose,
  VisualSurfaces,
};

use crate::scene::ModelFiles;

/// A model with everything a scene draws it by, read once.
pub struct SceneModel {
  /// What it is called in the log.
  pub label: String,
  /// Where its textures and motions are looked for.
  pub roots: XrayRoots,
  pub package: VisualPackage,
  pub surfaces: Vec<XraySurfaceDescriptor>,
  /// What posing needs from the file, or `None` when the model carries no bind pose.
  pub motions: Option<VisualMotions>,
  pub dependencies: VisualDependencies,
}

impl SceneModel {
  /// Reads the model `files` hold at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree holds no such model or it cannot be read.
  pub fn read(path: &XrayLogicalPath, files: &ModelFiles) -> XrfResult<Self> {
    let search: &XraySearch = files.get_search();
    let asset = search
      .find(path.as_str())?
      .ok_or_else(|| XrfError::not_found(format!("The tree holds no model '{path}'")))?;
    let file = search.read_parsed(&asset, OgfFile::read_from_bytes)?;

    Ok(Self::of_file(path.as_str(), &file, search, files.get_roots()))
  }

  /// The model `file` holds, its references resolved through a `search` of `roots`.
  pub fn of_file(label: &str, file: &OgfFile, search: &XraySearch, roots: &XrayRoots) -> Self {
    Self::of_package(label, VisualPacker::pack(file), VisualMotions::of(file), search, roots)
  }

  /// A model packed already, its references resolved through a `search` of `roots`.
  pub fn of_package(
    label: &str,
    package: VisualPackage,
    motions: Option<VisualMotions>,
    search: &XraySearch,
    roots: &XrayRoots,
  ) -> Self {
    Self {
      label: String::from(label),
      roots: roots.clone(),
      surfaces: VisualSurfaces::describe(
        &XraySurfaceResolver::open(search, XrayTextureScope::shared()),
        &package.description,
      ),
      dependencies: VisualDependencies::resolve(&package.description, search),
      package,
      motions,
    }
  }

  /// The sphere it is drawn within, in renderer space, standing in `pose` or as bound without one, less what hangs from
  /// `hidden_bones`; none where nothing of it is drawn.
  pub fn measure(&self, pose: Option<&VisualRestPose>, hidden_bones: &[u32]) -> Option<Sphere> {
    VisualExtent::measure(&self.package, pose, hidden_bones)
  }

  /// Refuses a name of `bones` the model has no bone by.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first it lacks.
  pub fn require_bones(&self, bones: &[String]) -> XrfResult {
    match bones
      .iter()
      .find(|name| !self.package.description.bones.iter().any(|bone| bone.name == **name))
    {
      Some(unknown) => Err(XrfError::not_found(format!("The model has no bone '{unknown}'"))),
      None => Ok(()),
    }
  }

  /// The bones `is_hidden` names, by index, each with every bone under it.
  pub fn list_hidden_bones(&self, is_hidden: impl Fn(&str) -> bool) -> Vec<u32> {
    Self::spread_hidden(&self.package.description.bones, is_hidden)
  }

  /// The bones of `bones` that `is_hidden` names, by index, each with every bone under it.
  pub(crate) fn spread_hidden(bones: &[VisualBone], is_hidden: impl Fn(&str) -> bool) -> Vec<u32> {
    let mut hidden: Vec<bool> = bones.iter().map(|bone| is_hidden(&bone.name)).collect();

    // A file may list a bone before its parent, so what hides is carried down until nothing more does.
    loop {
      let newly: Vec<usize> = (0..bones.len())
        .filter(|index| !hidden[*index])
        .filter(|index| {
          bones[*index]
            .parent_index
            .is_some_and(|parent| hidden.get(parent as usize).copied().unwrap_or(false))
        })
        .collect();

      if newly.is_empty() {
        break;
      }

      for index in newly {
        hidden[index] = true;
      }
    }

    (0..bones.len() as u32)
      .filter(|index| hidden[*index as usize])
      .collect()
  }
}
