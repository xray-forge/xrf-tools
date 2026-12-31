use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfFile;
use xrf_math::{Aabb, Vector3d};
use xrf_mesh::Mesh;
use xrf_model_gltf_import::{GltfClipImport, GltfModelImport, GltfModelSource, ModelImageReference, ModelPart};
use xrf_skeleton::{ClipSet, Skeleton};
use xrf_vfs::XraySearch;
use xrf_visual::{AnimatedSkeleton, AnimationLibrary, VisualPackage, VisualPacker};

use crate::visuals::authored_file::AuthoredFile;

/// Model of an authored glTF file, read whole: its author can mend the file, so any fault in it is an error.
pub(crate) struct AuthoredModel {
  pub(crate) package: VisualPackage,
  /// Picture of the file's own that each submesh is coloured by, or `None` for one coloured by its material's texture.
  pub(crate) images: Vec<Option<ModelImageReference>>,
  pub(crate) bounds: Aabb,
  /// Bones with the clips of the file, none for a rigid model.
  pub(crate) skeleton: AnimatedSkeleton,
  /// Materials to replace that the file does not have.
  pub(crate) unused_materials: Vec<String>,
}

impl AuthoredModel {
  /// Reads and packs the model of `authored`, with other materials in place of its own.
  ///
  /// # Errors
  ///
  /// Returns the first reason that the file is refused for.
  pub(crate) fn read(authored: &AuthoredFile, search: &XraySearch) -> XrfResult<Self> {
    let source: GltfModelSource<'_> = GltfModelSource::new(search, &authored.path)?;
    let file: GltfFile = source.read()?;
    let model: GltfModelImport<'_> = GltfModelImport::new(&file)?.with_material_remaps(&authored.material_remaps);
    let parts: Vec<ModelPart> = model.read_parts()?;
    let images: Vec<Option<ModelImageReference>> = parts
      .iter()
      .map(|it| match it.base_color_image {
        Some(index) => source.find_own_image(&file, index),
        None => Ok(None),
      })
      .collect::<XrfResult<_>>()?;
    let meshes: Vec<Mesh> = parts.into_iter().map(|it| it.mesh).collect();
    let bounds: Aabb = Aabb::from_points(meshes.iter().flat_map(|it| &it.positions).copied().map(Vector3d::from))
      .ok_or_else(|| XrfError::invalid("it has no vertices"))?;
    let package: VisualPackage = VisualPacker::pack_model(meshes, &model.read_skeleton()?);

    // Everything that would not pack is refused before, with the node at fault.
    if let Some((_, reason)) = package.description.submeshes.iter().find_map(|it| it.skipped()) {
      return Err(XrfError::invalid(reason));
    }

    let unused_materials: Vec<String> = model.list_unused_remaps().map(|it| it.from.clone()).collect();

    Ok(Self {
      package,
      images,
      bounds,
      unused_materials,
      skeleton: Self::create_skeleton(file)?,
    })
  }

  /// Reads the skeleton of `authored` alone, with the clips of the file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read, or a bone, a hit shape or a clip is refused.
  pub(crate) fn read_skeleton(authored: &AuthoredFile, search: &XraySearch) -> XrfResult<AnimatedSkeleton> {
    Self::create_skeleton(GltfModelSource::new(search, &authored.path)?.read()?)
  }

  fn create_skeleton(file: GltfFile) -> XrfResult<AnimatedSkeleton> {
    let skeleton: Skeleton = GltfModelImport::new(&file)?.read_skeleton()?;
    let clips: ClipSet = GltfClipImport::read(file)?;
    // A set keeps the whole file in memory, which one without clips has no need of.
    let library: Option<AnimationLibrary> = (!clips.clips.is_empty()).then(|| AnimationLibrary::new(clips));

    Ok(AnimatedSkeleton::new(
      skeleton,
      library.map(Arc::new).into_iter().collect(),
    ))
  }
}
