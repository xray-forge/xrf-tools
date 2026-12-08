use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_ogf::{OgfBone, OgfBoneIkData, OgfBonesChunk, OgfFile, OgfIkDataChunk, OgfSkeleton, OgfUserDataChunk};
use xrf_omf::OmfFile;
use xrf_skeleton::{SkeletonMotion, SkeletonMotionBank, SkeletonPart};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::animation::animated_skeleton::AnimatedSkeleton;
use crate::animation::animation_library::AnimationLibrary;
use crate::pack::visual::motion::visual_motion_bake::VisualMotionBake;
use crate::pack::visual::motion::visual_motion_baker::VisualMotionBaker;
use crate::pack::visual::motion::visual_motion_pose::VisualMotionPose;
use crate::resolve::visual_dependencies::VisualDependencies;

/// What reads one motion onto a skeleton, given its bones and their binds, and the motion with its bank's partitions.
type MotionReader<T> = fn(&[OgfBone], &[OgfBoneIkData], &[SkeletonPart], &SkeletonMotion) -> XrfResult<T>;

/// What posing a visual needs from its file, read once so a motion costs no re-read: its bones with their binds, and the
/// motions it carries itself. Motions it references are read from the animation files its dependencies located.
pub struct VisualMotions {
  pub bones: Vec<OgfBone>,
  pub binds: Vec<OgfBoneIkData>,
  /// The motions the file carries itself, none when it animates only from referenced omf files.
  pub embedded: Option<SkeletonMotionBank>,
  /// Ini text the visual carries for its owner (`LL_UserData`).
  pub user_data: Option<String>,
}

impl VisualMotions {
  /// What a visual offers for posing, or nothing when it carries no bind pose to pose from.
  pub fn of(file: &OgfFile) -> Option<Self> {
    Self::assemble(file.bones.as_ref()?, file.ik_data.as_ref()?, file.motions.as_ref())
      .map(|motions| motions.with_user_data(file.user_data.as_ref()))
  }

  /// What a visual's skeleton chunks offer for posing, read without its meshes; nothing without a bind pose.
  pub fn of_skeleton(skeleton: &OgfSkeleton) -> Option<Self> {
    Self::assemble(
      skeleton.bones.as_ref()?,
      skeleton.ik_data.as_ref()?,
      skeleton.motions.as_ref(),
    )
    .map(|motions| motions.with_user_data(skeleton.user_data.as_ref()))
  }

  /// Bones paired with their binds, and the embedded motions; nothing when the bones and binds do not pair.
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

  /// Keeps the visual's `user_data` chunk text.
  fn with_user_data(mut self, user_data: Option<&OgfUserDataChunk>) -> Self {
    self.user_data = user_data.map(|chunk| chunk.user_data.clone());
    self
  }

  /// Bakes one named motion onto the skeleton.
  ///
  /// # Errors
  ///
  /// Returns an error when no source the visual names carries the motion, or when the one that does cannot be posed onto
  /// this skeleton.
  pub fn bake_named(
    &self,
    search: &XraySearch,
    dependencies: &VisualDependencies,
    name: &str,
  ) -> XrfResult<VisualMotionPose> {
    self.read_named(search, dependencies, (name, "pose"), VisualMotionBaker::bake)
  }

  /// Describes one named motion as a bake of it onto the skeleton would hold it, posing no frame.
  ///
  /// # Errors
  ///
  /// Returns an error where [`Self::bake_named`] would.
  pub fn describe_named(
    &self,
    search: &XraySearch,
    dependencies: &VisualDependencies,
    name: &str,
  ) -> XrfResult<VisualMotionBake> {
    self.read_named(search, dependencies, (name, "describe"), VisualMotionBaker::describe)
  }

  /// What the visual plays motions on while a game runs: its skeleton with the motions it embeds, then each referenced
  /// animation file's, every file parsed once through the search's cache for every visual naming it. A file that cannot
  /// be read is left out and logged.
  ///
  /// # Errors
  ///
  /// Returns an error when the bind records do not pair with the bones.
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

  /// Every motion name the visual can play, embedded ones first then each referenced file's.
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

  /// Reads one named motion through `read`: the embedded one of that name first, then the first referenced file's;
  /// `verb` says what was done in a refusal.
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

  /// One animation file a dependency located, read and parsed.
  fn read_omf(search: &XraySearch, asset: &XrayAsset) -> XrfResult<OmfFile> {
    let bytes: Vec<u8> = search
      .read_asset(asset)
      .map_err(|error| XrfError::invalid(format!("Failed to read '{}': {error}", asset.get_logical_path())))?;

    OmfFile::read_from_bytes(bytes)
      .map_err(|error| XrfError::invalid(format!("Failed to parse '{}': {error}", asset.get_logical_path())))
  }
}
