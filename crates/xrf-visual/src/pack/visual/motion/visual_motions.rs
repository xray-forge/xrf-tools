use std::sync::Arc;

use xray_ogf::{OgfBone, OgfBoneIkData, OgfBonesChunk, OgfFile, OgfIkDataChunk, OgfSkeleton, OgfUserDataChunk};
use xray_omf::OmfFile;
use xray_skeleton::{SkeletonMotion, SkeletonMotionBank, SkeletonPart};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::animation::animated_skeleton::AnimatedSkeleton;
use crate::animation::animation_library::AnimationLibrary;
use crate::pack::visual::motion::visual_motion_bake::VisualMotionBake;
use crate::pack::visual::motion::visual_motion_baker::VisualMotionBaker;
use crate::pack::visual::motion::visual_motion_pose::VisualMotionPose;
use crate::resolve::visual_dependencies::VisualDependencies;

/// Function that reads one motion onto a skeleton of bones and binds, with the partitions of the motion's bank.
type MotionReader<T> = fn(&[OgfBone], &[OgfBoneIkData], &[SkeletonPart], &SkeletonMotion) -> XrfResult<T>;

/// Skeleton, embedded motions and user data of a visual, kept so that posing a motion does not read the file again.
///
/// Referenced motions are read from the animation files that [`VisualDependencies`] located.
pub struct VisualMotions {
  pub bones: Vec<OgfBone>,
  pub binds: Vec<OgfBoneIkData>,
  /// Motions stored in the file, or `None` when it only references OMF files.
  pub embedded: Option<SkeletonMotionBank>,
  /// Ini text of the visual (`LL_UserData`).
  pub user_data: Option<String>,
}

impl VisualMotions {
  /// Creates the motions of a visual, or returns `None` when it has no bind pose.
  pub fn of(file: &OgfFile) -> Option<Self> {
    Self::assemble(file.bones.as_ref()?, file.ik_data.as_ref()?, file.motions.as_ref())
      .map(|motions| motions.with_user_data(file.user_data.as_ref()))
  }

  /// Creates the motions of a visual from its skeleton chunks alone, or returns `None` when it has no bind pose.
  pub fn of_skeleton(skeleton: &OgfSkeleton) -> Option<Self> {
    Self::assemble(
      skeleton.bones.as_ref()?,
      skeleton.ik_data.as_ref()?,
      skeleton.motions.as_ref(),
    )
    .map(|motions| motions.with_user_data(skeleton.user_data.as_ref()))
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
      user_data: None,
    })
  }

  /// Sets the text of the visual's `user_data` chunk.
  fn with_user_data(mut self, user_data: Option<&OgfUserDataChunk>) -> Self {
    self.user_data = user_data.map(|chunk| chunk.user_data.clone());
    self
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

  /// Creates the skeleton that plays the embedded motions, then those of each referenced animation file.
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
      .map(|bank| AnimationLibrary::new(bank.clone()));
    let referenced = dependencies
      .motions
      .iter()
      .flat_map(|dependency| dependency.resolution.get_assets())
      .filter_map(|asset| {
        search
          .read_parsed(asset, AnimationLibrary::read_from_bytes)
          .inspect_err(|error| log::warn!("Animations '{}' cannot be read: {error}", asset.get_logical_path()))
          .ok()
      });
    let libraries: Vec<Arc<AnimationLibrary>> = embedded.map(Arc::new).into_iter().chain(referenced).collect();

    AnimatedSkeleton::new(&self.bones, &self.binds, libraries)
      .map(|skeleton| skeleton.with_user_data(self.user_data.clone()))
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
        let Ok(omf) = Self::read_omf(search, asset) else {
          continue;
        };

        for name in omf.bank.list_motion_names() {
          if !names.iter().any(|it| it == name) {
            names.push(String::from(name));
          }
        }
      }
    }

    names
  }

  /// Reads one motion by name with `read`, from the embedded motions first, then from the referenced files.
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

    for dependency in &dependencies.motions {
      for asset in dependency.resolution.get_assets() {
        searched += 1;

        let Ok(omf) = Self::read_omf(search, asset) else {
          continue;
        };

        if let Some(motion) = omf.bank.find_motion(name) {
          return read(&self.bones, &self.binds, &omf.bank.parts, motion)
            .map_err(|error| XrfError::invalid(format!("Failed to {verb} motion '{name}': {error}")));
        }
      }
    }

    Err(XrfError::not_found(format!(
      "Motion '{name}' is in none of the {searched} animation files this visual references"
    )))
  }

  /// Reads and parses one animation file.
  fn read_omf(search: &XraySearch, asset: &XrayAsset) -> XrfResult<OmfFile> {
    let bytes: Vec<u8> = search
      .read_asset(asset)
      .map_err(|error| XrfError::invalid(format!("Failed to read '{}': {error}", asset.get_logical_path())))?;

    OmfFile::read_from_bytes(bytes)
      .map_err(|error| XrfError::invalid(format!("Failed to parse '{}': {error}", asset.get_logical_path())))
  }
}
