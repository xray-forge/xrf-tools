use xray_omf::OmfFile;
use xray_skeleton::SkeletonMotionBank;
use xrf_error::XrfResult;
use xrf_gltf::json::{Index, Node};
use xrf_gltf::{GltfBuilder, GltfFormat, read_gltf_document};
use xrf_job::parallel::prelude::*;
use xrf_vfs::{XrayLogicalPath, XraySearch};
use xrf_visual::VisualBone;

use crate::clip::clip_group::ClipGroup;
use crate::clip::clip_skeleton::ClipSkeleton;
use crate::clip::clip_skeletons::ClipSkeletons;
use crate::clip::imported_clips::ImportedClips;
use crate::clip::model_clips::ModelClips;
use crate::definition::definition_name::DefinitionName;
use crate::definition::model_bones::ModelBones;
use crate::model_place::ModelPlace;
use crate::model_skeleton::ModelSkeleton;

/// Turns X-Ray motion banks into glTF files of clips, each with the skeleton the clips move.
pub struct XrayMotionImport {
  skeletons: ClipSkeletons,
  format: GltfFormat,
}

impl XrayMotionImport {
  /// Creates an import that finds skeletons in `search`, whose every model is read now, and writes clips in `format`.
  pub fn new(search: &XraySearch, format: GltfFormat) -> Self {
    Self {
      format,
      skeletons: ClipSkeletons::read(search),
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
    let skeleton: &ClipSkeleton = self.skeletons.find(path, &bones)?;
    let names: Vec<String> = Self::name_clips(&bank);
    let files: Vec<XrfResult<ImportedClips>> = Self::split(&names)
      .par_iter()
      .map(|group| self.import_group(&bank, &names, group, &skeleton.bones, path))
      .collect();

    // Not collected in parallel, which returns any of the errors and not the first.
    files.into_iter().collect()
  }

  /// Returns the places of the files that the bank held in `omf` becomes in `format`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read, or its path without its extension is no path.
  pub fn list_files(omf: Vec<u8>, path: &XrayLogicalPath, format: GltfFormat) -> XrfResult<Vec<XrayLogicalPath>> {
    let bank: SkeletonMotionBank = OmfFile::read_from_bytes(omf)?.bank;

    Self::split(&Self::name_clips(&bank))
      .iter()
      .map(|it| ModelPlace::name_group(path, it.name.as_deref(), format))
      .collect()
  }

  /// Returns whether `gltf` is as this import wrote it for the bank at `path`, and not saved by an editor since.
  pub fn is_written_from(gltf: &[u8], path: &XrayLogicalPath) -> bool {
    let prefix: String = ModelPlace::name_prefix(path);

    read_gltf_document(gltf).is_ok_and(|it| {
      it.asset.generator.as_deref() == Some(ModelPlace::GENERATOR)
        && it.meshes.is_empty()
        && !it.animations.is_empty()
        && it
          .animations
          .iter()
          .all(|it| it.name.as_ref().is_some_and(|it| it.starts_with(&prefix)))
    })
  }

  /// Returns the name of each motion's clip without the prefix.
  fn name_clips(bank: &SkeletonMotionBank) -> Vec<String> {
    DefinitionName::clean_all(&bank.list_motion_names().collect::<Vec<&str>>())
  }

  fn split(names: &[String]) -> Vec<ClipGroup> {
    ClipGroup::split(&names.iter().map(String::as_str).collect::<Vec<&str>>())
  }

  fn import_group(
    &self,
    bank: &SkeletonMotionBank,
    names: &[String],
    group: &ClipGroup,
    bones: &[VisualBone],
    path: &XrayLogicalPath,
  ) -> XrfResult<ImportedClips> {
    let written: XrayLogicalPath = ModelPlace::name_group(path, group.name.as_deref(), self.format)?;
    let bones: ModelBones<'_> = ModelBones::new(bones);
    let mut builder: GltfBuilder = GltfBuilder::new(ModelPlace::GENERATOR);
    let nodes: ModelSkeleton = ModelSkeleton::push_into(&mut builder, &bones, &[])?;
    let mut clips: ModelClips = ModelClips::new(ModelPlace::name_prefix(path), &nodes, &bones, &bank.parts)?;

    for motion in &group.motions {
      clips.push(&mut builder, &bank.motions[*motion], &names[*motion])?;
    }

    let root: Index<Node> = builder.push(Node {
      children: Some(nodes.roots),
      name: Some(format!("{}_skeleton", ModelPlace::get_stem(&written))),
      ..Node::default()
    });

    Ok(ImportedClips {
      content: builder.into_content(root, self.format, ModelPlace::get_stem(&written))?,
      name: DefinitionName::of_file(&written),
      skipped_translations: std::mem::take(&mut clips.skipped_translations),
      clip_set: clips.into_set(&written),
      path: written,
    })
  }
}
