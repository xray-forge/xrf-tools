use xray_omf::OmfFile;
use xray_skeleton::SkeletonMotionBank;
use xrf_error::XrfResult;
use xrf_gltf::json::{Index, Node};
use xrf_gltf::{GltfBuilder, read_glb_document};
use xrf_job::parallel::prelude::*;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::clip::clip_group::ClipGroup;
use crate::clip::clip_skeleton::ClipSkeleton;
use crate::clip::imported_clips::ImportedClips;
use crate::clip::model_clips::ModelClips;
use crate::model_place::ModelPlace;
use crate::model_skeleton::ModelSkeleton;

/// Turns X-Ray motion banks into glTF files of clips, each with the skeleton the clips move.
pub struct XrayMotionImport {
  skeletons: Vec<ClipSkeleton>,
}

impl XrayMotionImport {
  /// Creates an import that finds skeletons in `search`, whose every model is read now.
  pub fn new(search: &XraySearch) -> Self {
    Self {
      skeletons: ClipSkeleton::list(search),
    }
  }

  /// Imports the bank held in `omf`, whose place in its tree is `path`. A large bank becomes several files, by the
  /// first words of the motions' names.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read, no model has the skeleton it moves, or a motion cannot be taken
  /// whole.
  pub fn import(&self, omf: Vec<u8>, path: &XrayLogicalPath) -> XrfResult<Vec<ImportedClips>> {
    let bank: SkeletonMotionBank = OmfFile::read_from_bytes(omf)?.bank;
    let bones: Vec<&str> = bank.list_bone_names().collect();
    let skeleton: &ClipSkeleton = ClipSkeleton::find(&self.skeletons, path, &bones)?;
    let names: Vec<&str> = bank.list_motion_names().collect();

    let files: Vec<XrfResult<ImportedClips>> = ClipGroup::split(&names)
      .par_iter()
      .map(|group| Self::import_group(&bank, group, skeleton, path))
      .collect();

    // Not collected in parallel, which returns any of the errors and not the first.
    files.into_iter().collect()
  }

  /// Returns the places of the files that the bank held in `omf` becomes.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read, or its path without its extension is no path.
  pub fn list_files(omf: Vec<u8>, path: &XrayLogicalPath) -> XrfResult<Vec<XrayLogicalPath>> {
    let bank: SkeletonMotionBank = OmfFile::read_from_bytes(omf)?.bank;

    ClipGroup::split(&bank.list_motion_names().collect::<Vec<&str>>())
      .iter()
      .map(|it| ModelPlace::name_group(path, it.name.as_deref()))
      .collect()
  }

  /// Returns whether `glb` is as this import wrote it for the bank at `path`, and not saved by an editor since.
  pub fn is_written_from(glb: &[u8], path: &XrayLogicalPath) -> bool {
    let prefix: String = ModelPlace::name_prefix(path);

    read_glb_document(glb).is_ok_and(|it| {
      it.asset.generator.as_deref() == Some(ModelPlace::GENERATOR)
        && it.meshes.is_empty()
        && !it.animations.is_empty()
        && it
          .animations
          .iter()
          .all(|it| it.name.as_ref().is_some_and(|it| it.starts_with(&prefix)))
    })
  }

  fn import_group(
    bank: &SkeletonMotionBank,
    group: &ClipGroup,
    skeleton: &ClipSkeleton,
    path: &XrayLogicalPath,
  ) -> XrfResult<ImportedClips> {
    let written: XrayLogicalPath = ModelPlace::name_group(path, group.name.as_deref())?;
    let mut builder: GltfBuilder = GltfBuilder::new(ModelPlace::GENERATOR);
    let nodes: ModelSkeleton = ModelSkeleton::push_into(&mut builder, &skeleton.bones, &[])?;
    let mut clips: ModelClips = ModelClips::new(ModelPlace::name_prefix(path), &nodes, &skeleton.bones, &bank.parts)?;

    for motion in &group.motions {
      clips.push(&mut builder, &bank.motions[*motion])?;
    }

    let root: Index<Node> = builder.push(Node {
      children: Some(nodes.roots),
      name: Some(format!("{}_skeleton", ModelPlace::get_stem(&written))),
      ..Node::default()
    });

    Ok(ImportedClips {
      bytes: builder.into_glb(root)?,
      clips: clips.count(),
      skipped_translations: clips.skipped_translations,
      path: written,
    })
  }
}
