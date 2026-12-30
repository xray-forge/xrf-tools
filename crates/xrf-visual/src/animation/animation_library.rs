use std::sync::{Arc, OnceLock};

use xray_omf::OmfFile;
use xray_skeleton::{SkeletonBoneMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonPart};
use xrf_collections::HashMap;
use xrf_error::XrfResult;

/// Motions of one animation file or one visual, parsed once and shared by every skeleton that plays them.
///
/// Each motion's keys are decoded the first time it plays.
pub struct AnimationLibrary {
  bank: SkeletonMotionBank,
  /// Name of each motion as written, shared by its clips.
  labels: Vec<Arc<str>>,
  /// Index of each motion by its lowercased name, the first of a name winning, as `motions_value::load` keys them.
  names: HashMap<String, usize>,
  /// Keys of each motion by run, decoded on first play; `None` for a payload that does not match the partitions.
  decoded: Vec<OnceLock<Option<Arc<[SkeletonBoneMotion]>>>>,
}

impl AnimationLibrary {
  /// Creates a library of a bank's motions.
  pub fn new(bank: SkeletonMotionBank) -> Self {
    let mut names: HashMap<String, usize> = HashMap::with_capacity(bank.motions.len());

    for (index, name) in bank.list_motion_names().enumerate() {
      names.entry(name.to_lowercase()).or_insert(index);
    }

    Self {
      labels: bank.list_motion_names().map(Arc::from).collect(),
      decoded: bank.motions.iter().map(|_| OnceLock::new()).collect(),
      names,
      bank,
    }
  }

  /// Creates a library of an animation file's motions.
  pub fn of_omf(file: OmfFile) -> Self {
    Self::new(file.bank)
  }

  /// Reads a library from the bytes of an animation file.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not parse.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Ok(Self::of_omf(OmfFile::read_from_bytes(bytes)?))
  }

  /// Returns the motions and partitions as the file stores them.
  pub(crate) fn get_bank(&self) -> &SkeletonMotionBank {
    &self.bank
  }

  /// Returns the partitions the motions play on.
  pub fn get_parts(&self) -> &[SkeletonPart] {
    &self.bank.parts
  }

  /// Returns the number of motions.
  pub fn count(&self) -> usize {
    self.decoded.len()
  }

  /// Returns every motion name, in file order.
  pub fn list_names(&self) -> impl Iterator<Item = &str> {
    self.labels.iter().map(|it| &**it)
  }

  /// Finds the index of a motion by name.
  ///
  /// Names are stored in lowercase and `name` is compared unchanged, so only a lowercase query matches, as in
  /// `ID_Cycle_Safe`.
  pub(crate) fn find(&self, name: &str) -> Option<usize> {
    self.names.get(name).copied()
  }

  /// Returns the name and definition of the motion at `index`.
  pub(crate) fn get_definition(&self, index: usize) -> (&Arc<str>, &SkeletonMotionDefinition) {
    (&self.labels[index], &self.bank.motions[index].definition)
  }

  /// Returns the declared number of frames of the motion at `index`.
  pub(crate) fn get_frames(&self, index: usize) -> u32 {
    self.bank.motions[index].payload.count
  }

  /// Returns the keys of the motion at `index`, one run per partition bone, decoding them on the first call.
  ///
  /// Returns `None`, logged once, when the payload does not match the partitions.
  pub(crate) fn decode(&self, index: usize) -> Option<Arc<[SkeletonBoneMotion]>> {
    self.decoded[index]
      .get_or_init(|| {
        self.bank.motions[index]
          .payload
          .decode_bone_motions(self.bank.get_bones_count())
          .inspect_err(|error| {
            log::warn!("Motion '{}' cannot be played: {error}", self.labels[index]);
          })
          .ok()
          .map(Arc::from)
      })
      .clone()
  }
}
