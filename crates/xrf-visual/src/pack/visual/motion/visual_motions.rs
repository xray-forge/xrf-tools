use std::sync::Arc;

use xray_ogf::{OgfBone, OgfBoneIkData, OgfBonesChunk, OgfFile, OgfIkDataChunk, OgfSkeleton};
use xray_skeleton::{SkeletonMotion, SkeletonMotionBank, SkeletonPart};
use xrf_error::{XrfError, XrfResult};
use xrf_skeleton_xray_import::{XrayClipImport, XraySkeletonImport};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::animation::animated_skeleton::AnimatedSkeleton;
use crate::animation::animation_library::AnimationLibrary;
use crate::pack::visual::motion::motion_file::MotionFile;
use crate::pack::visual::motion::visual_motion_bake::VisualMotionBake;
use crate::pack::visual::motion::visual_motion_baker::VisualMotionBaker;
use crate::pack::visual::motion::visual_motion_pose::VisualMotionPose;
use crate::resolve::visual_dependencies::VisualDependencies;

/// Function that reads one motion onto a skeleton of bones and binds, with the partitions of the motion's bank.
type MotionReader<T> = fn(&[OgfBone], &[OgfBoneIkData], &[SkeletonPart], &SkeletonMotion) -> XrfResult<T>;

/// Skeleton and embedded motions of a visual, kept so that posing a motion does not read the file again.
///
/// Referenced motions are read from the animation files that [`VisualDependencies`] located. Where several files have a
/// motion of one name, that of the last one plays (xray16: `CKinematicsAnimated::ID_Cycle_Safe`).
pub struct VisualMotions {
  pub bones: Vec<OgfBone>,
  pub binds: Vec<OgfBoneIkData>,
  /// Motions stored in the file, or `None` when it only references OMF files.
  pub embedded: Option<SkeletonMotionBank>,
}

impl VisualMotions {
  /// Creates the motions of a visual, or returns `None` when it has no bind pose.
  pub fn of(file: &OgfFile) -> Option<Self> {
    Self::assemble(file.bones.as_ref()?, file.ik_data.as_ref()?, file.motions.as_ref())
  }

  /// Creates the motions of a visual from its skeleton chunks alone, or returns `None` when it has no bind pose.
  pub fn of_skeleton(skeleton: &OgfSkeleton) -> Option<Self> {
    Self::assemble(
      skeleton.bones.as_ref()?,
      skeleton.ik_data.as_ref()?,
      skeleton.motions.as_ref(),
    )
  }

  /// Pairs the bones with their binds, or returns `None` when they do not match.
  fn assemble(bones: &OgfBonesChunk, binds: &OgfIkDataChunk, embedded: Option<&SkeletonMotionBank>) -> Option<Self> {
    if bones.bones.len() != binds.bones.len() {
      return None;
    }

    Some(Self {
      bones: bones.bones.clone(),
      binds: binds.bones.clone(),
      embedded: embedded.cloned(),
    })
  }

  /// Bakes one motion by name onto the skeleton.
  ///
  /// # Errors
  ///
  /// Returns an error when neither the visual nor its animation files hold the motion, or it cannot be posed on this
  /// skeleton.
  pub fn bake_named(
    &self,
    search: &XraySearch,
    dependencies: &VisualDependencies,
    name: &str,
  ) -> XrfResult<VisualMotionPose> {
    self.read_named(search, dependencies, (name, "pose"), VisualMotionBaker::bake)
  }

  /// Describes one motion by name without posing a frame.
  ///
  /// # Errors
  ///
  /// Returns an error in the same cases as [`Self::bake_named`].
  pub fn describe_named(
    &self,
    search: &XraySearch,
    dependencies: &VisualDependencies,
    name: &str,
  ) -> XrfResult<VisualMotionBake> {
    self.read_named(search, dependencies, (name, "describe"), VisualMotionBaker::describe)
  }

  /// Creates the skeleton that plays the embedded motions, then those of each referenced animation file, from the last.
  ///
  /// Files are parsed once and shared through the search's cache. A file that cannot be read is logged and left out.
  ///
  /// # Errors
  ///
  /// Returns an error when the bind records do not match the bones.
  pub fn read_skeleton(&self, search: &XraySearch, dependencies: &VisualDependencies) -> XrfResult<AnimatedSkeleton> {
    let embedded: Option<AnimationLibrary> = self
      .embedded
      .as_ref()
      .filter(|bank| !bank.motions.is_empty())
      .map(|bank| AnimationLibrary::new(XrayClipImport::read_bank(bank.clone())));
    let referenced = Self::list_files(dependencies).filter_map(|asset| {
      Self::read_file(search, asset)
        .map(|file| Arc::clone(&file.library))
        .inspect_err(|error| log::warn!("Animations '{}' cannot be read: {error}", asset.get_logical_path()))
        .ok()
    });
    let libraries: Vec<Arc<AnimationLibrary>> = embedded.map(Arc::new).into_iter().chain(referenced).collect();

    Ok(AnimatedSkeleton::new(
      XraySkeletonImport::read(&self.bones, &self.binds)?,
      libraries,
    ))
  }

  /// Creates the skeleton without motions, which stays in its bind pose.
  ///
  /// # Errors
  ///
  /// Returns an error when the bind records do not match the bones.
  pub fn create_bind_skeleton(&self) -> XrfResult<AnimatedSkeleton> {
    Ok(AnimatedSkeleton::new(
      XraySkeletonImport::read(&self.bones, &self.binds)?,
      Vec::new(),
    ))
  }

  /// Returns every playable motion name once, embedded ones first; unreadable files are left out.
  pub fn list_names(&self, search: &XraySearch, dependencies: &VisualDependencies) -> Vec<String> {
    let mut names: Vec<String> = self
      .embedded
      .iter()
      .flat_map(SkeletonMotionBank::list_motion_names)
      .map(String::from)
      .collect();

    for dependency in &dependencies.motions {
      for asset in dependency.resolution.get_assets() {
        let Ok(file) = Self::read_file(search, asset) else {
          continue;
        };

        for name in file.bank.list_motion_names() {
          if !names.iter().any(|it| it == name) {
            names.push(String::from(name));
          }
        }
      }
    }

    names
  }

  /// Returns the names of [`Self::list_names`] when every animation file is there to give its own.
  ///
  /// # Errors
  ///
  /// Returns an error when a reference finds no animation file, or one that it finds cannot be read.
  pub fn read_names(&self, search: &XraySearch, dependencies: &VisualDependencies) -> XrfResult<Vec<String>> {
    for dependency in &dependencies.motions {
      let assets: &[XrayAsset] = dependency.resolution.get_assets();

      if assets.is_empty() {
        return Err(XrfError::not_found(format!(
          "Animations '{}' are not found",
          dependency.reference
        )));
      }

      for asset in assets {
        Self::read_file(search, asset).map_err(|error| {
          XrfError::invalid(format!(
            "Animations '{}' cannot be read: {error}",
            asset.get_logical_path()
          ))
        })?;
      }
    }

    Ok(self.list_names(search, dependencies))
  }

  /// Reads one motion by name with `read`, from the embedded motions first, then from the referenced files, from
  /// the last.
  ///
  /// `verb` names the action in error messages.
  fn read_named<T>(
    &self,
    search: &XraySearch,
    dependencies: &VisualDependencies,
    (name, verb): (&str, &str),
    read: MotionReader<T>,
  ) -> XrfResult<T> {
    if let Some(bank) = &self.embedded
      && let Some(motion) = bank.find_motion(name)
    {
      return read(&self.bones, &self.binds, &bank.parts, motion)
        .map_err(|error| XrfError::invalid(format!("Failed to {verb} embedded motion '{name}': {error}")));
    }

    let mut searched: usize = 0;

    for asset in Self::list_files(dependencies) {
      searched += 1;

      let Ok(file) = Self::read_file(search, asset) else {
        continue;
      };

      if let Some(motion) = file.bank.find_motion(name) {
        return read(&self.bones, &self.binds, &file.bank.parts, motion)
          .map_err(|error| XrfError::invalid(format!("Failed to {verb} motion '{name}': {error}")));
      }
    }

    Err(XrfError::not_found(format!(
      "Motion '{name}' is in none of the {searched} animation files this visual references"
    )))
  }

  /// Lists the referenced animation files, the one whose motions win first.
  fn list_files(dependencies: &VisualDependencies) -> impl Iterator<Item = &XrayAsset> {
    dependencies
      .motions
      .iter()
      .rev()
      .flat_map(|dependency| dependency.resolution.get_assets().iter().rev())
  }

  /// Reads one animation file, parsed once where the search's cache retains animation files.
  fn read_file(search: &XraySearch, asset: &XrayAsset) -> XrfResult<Arc<MotionFile>> {
    search.read_parsed(asset, MotionFile::read_from_bytes)
  }
}
