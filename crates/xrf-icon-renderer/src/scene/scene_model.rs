use std::sync::Arc;

use xray_ogf::OgfFile;
use xrf_error::{XrfError, XrfResult};
use xrf_level_source::BindPoseVisual;
use xrf_material::{Material, XraySurfaceDescriptor, XrayTextureScope};
use xrf_material_xray_import::{XrayMaterialImport, XraySurfaceResolver};
use xrf_math::Sphere;
use xrf_vfs::{XrayAssetType, XrayLogicalPath, XrayRoots, XraySearch};
use xrf_visual::{
  AnimatedSkeleton, VisualBone, VisualDependencies, VisualExtent, VisualMotions, VisualPackage, VisualPacker,
  VisualRestPose,
};

use crate::scene::ModelFiles;

/// Model with everything a scene needs to draw it, read once.
pub struct SceneModel {
  /// Name of the model in logs.
  pub label: String,
  /// Roots that textures and motions are looked up in.
  pub roots: XrayRoots,
  pub package: VisualPackage,
  pub surfaces: Vec<XraySurfaceDescriptor>,
  /// Motions and skeleton, or `None` when the model has no bind pose or is read for a still picture.
  pub motions: Option<VisualMotions>,
  /// Bones without motions of a model read for a still picture, by which some of it is hidden.
  pub(crate) skeleton: Option<Arc<AnimatedSkeleton>>,
  pub dependencies: VisualDependencies,
}

impl SceneModel {
  /// Reads the model that the game draws for the visual at `path`, for a still picture of it. That is the `.ogf` there,
  /// or the glTF model of the same name.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree has no such model or it cannot be read.
  pub fn read(path: &XrayLogicalPath, files: &ModelFiles) -> XrfResult<Self> {
    let name: String = XrayAssetType::Ogf
      .get_rules()
      .and_then(|rules| rules.to_reference(path))
      .ok_or_else(|| XrfError::invalid(format!("'{path}' is no place of a visual")))?;

    Ok(Self::of_bind_pose(
      path,
      files.get_visuals().read_bind_pose(&name)?,
      files,
    ))
  }

  /// Reads the glTF file at `path` of the tree, for a still picture of it.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree has no such file or it cannot be read.
  pub fn read_gltf(path: &XrayLogicalPath, files: &ModelFiles) -> XrfResult<Self> {
    Ok(Self::of_bind_pose(
      path,
      files.get_visuals().read_gltf_bind_pose(path)?,
      files,
    ))
  }

  fn of_bind_pose(path: &XrayLogicalPath, visual: BindPoseVisual, files: &ModelFiles) -> Self {
    let BindPoseVisual {
      package,
      surfaces,
      skeleton,
    } = visual;

    Self {
      label: String::from(path.as_str()),
      roots: files.get_roots().clone(),
      dependencies: VisualDependencies::resolve(&package.description, files.get_search()),
      package,
      surfaces,
      motions: None,
      skeleton,
    }
  }

  /// Creates the model of a parsed `file`, resolving its references through `search`, a search of `roots`.
  pub fn of_file(label: &str, file: &OgfFile, search: &XraySearch, roots: &XrayRoots) -> Self {
    Self::of_package(label, VisualPacker::pack(file), VisualMotions::of(file), search, roots)
  }

  /// Creates the model of an already packed visual, resolving its references through `search`, a search of `roots`.
  pub fn of_package(
    label: &str,
    package: VisualPackage,
    motions: Option<VisualMotions>,
    search: &XraySearch,
    roots: &XrayRoots,
  ) -> Self {
    let resolver: XraySurfaceResolver = XraySurfaceResolver::open(search, XrayTextureScope::shared());

    Self {
      label: String::from(label),
      roots: roots.clone(),
      surfaces: package
        .description
        .submeshes
        .iter()
        .map(|submesh| resolver.describe_submesh(submesh.shader_name.as_deref(), submesh.texture_name.as_deref()))
        .collect(),
      dependencies: VisualDependencies::resolve(&package.description, search),
      package,
      motions,
      skeleton: None,
    }
  }

  /// Returns the material of each submesh, in order.
  pub fn list_materials(&self) -> Vec<Material> {
    self
      .package
      .description
      .submeshes
      .iter()
      .zip(&self.surfaces)
      .map(|(submesh, surface)| XrayMaterialImport::read(surface, submesh.texture_name.as_deref()))
      .collect()
  }

  /// Returns the sphere around the drawn model in renderer space, in `pose` or as bound, without the geometry on
  /// `hidden_bones`; `None` when nothing is drawn.
  pub fn measure(&self, pose: Option<&VisualRestPose>, hidden_bones: &[u32]) -> Option<Sphere> {
    VisualExtent::measure(&self.package, pose, hidden_bones)
  }

  /// Checks that the model has every bone named in `bones`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first bone it lacks.
  pub fn require_bones(&self, bones: &[String]) -> XrfResult {
    match bones
      .iter()
      .find(|name| !self.package.description.bones.iter().any(|bone| bone.name == **name))
    {
      Some(unknown) => Err(XrfError::not_found(format!("The model has no bone '{unknown}'"))),
      None => Ok(()),
    }
  }

  /// Returns the indices of the bones `is_hidden` selects and of every bone under them.
  pub fn list_hidden_bones(&self, is_hidden: impl Fn(&str) -> bool) -> Vec<u32> {
    Self::spread_hidden(&self.package.description.bones, is_hidden)
  }

  /// Returns the indices of the `bones` that `is_hidden` selects and of every bone under them.
  pub(crate) fn spread_hidden(bones: &[VisualBone], is_hidden: impl Fn(&str) -> bool) -> Vec<u32> {
    let mut hidden: Vec<bool> = bones.iter().map(|bone| is_hidden(&bone.name)).collect();

    // A file can list a bone before its parent, so one pass is not enough.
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
