use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfFile;
use xrf_math::{Aabb, Vector3d};
use xrf_mesh::Mesh;
use xrf_model_definition::MaterialRemap;
use xrf_model_gltf_import::{GltfClipImport, GltfModelImport};
use xrf_skeleton::{ClipSet, Skeleton};
use xrf_visual::{AnimatedSkeleton, AnimationLibrary, VisualPackage, VisualPacker};

/// Model of an authored glTF file, read whole: its author can mend the file, so any fault in it is an error.
pub(crate) struct AuthoredModel {
  pub(crate) package: VisualPackage,
  pub(crate) bounds: Aabb,
  /// Bones with the clips of the file, none for a rigid model.
  pub(crate) skeleton: AnimatedSkeleton,
  /// Materials to replace that the file does not have.
  pub(crate) unused_materials: Vec<String>,
}

impl AuthoredModel {
  /// Reads and packs the model of `file`, with other materials in place of its own.
  ///
  /// # Errors
  ///
  /// Returns the first reason that the file is refused for.
  pub(crate) fn read(file: GltfFile, material_remaps: &[MaterialRemap]) -> XrfResult<Self> {
    let model: GltfModelImport<'_> = GltfModelImport::new(&file)?.with_material_remaps(material_remaps);
    let meshes: Vec<Mesh> = model.read_meshes()?;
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
      bounds,
      unused_materials,
      skeleton: Self::read_skeleton(file)?,
    })
  }

  /// Reads the skeleton alone, with the clips of the file.
  ///
  /// # Errors
  ///
  /// Returns an error when a bone, a hit shape or a clip is refused.
  pub(crate) fn read_skeleton(file: GltfFile) -> XrfResult<AnimatedSkeleton> {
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
