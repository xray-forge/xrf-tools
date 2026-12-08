use std::sync::{Arc, OnceLock};

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_omf::OmfFile;
use xrf_skeleton::{SkeletonBoneMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonPart};

/// One set of motions, an animation file's or those a visual embeds, parsed once and shared by every skeleton playing
/// them: its partitions, each motion's definition and key payload, and each payload decoded the first time it plays.
pub struct AnimationLibrary {
  bank: SkeletonMotionBank,
  /// Each motion's name as written, shared by every clip of it.
  labels: Vec<Arc<str>>,
  /// Each motion by its name lowercased, the first of a key winning, as `motions_value::load` keys them.
  names: HashMap<String, usize>,
  /// Each motion's keys per run, decoded on first play; `None` for a payload its partitions do not match.
  decoded: Vec<OnceLock<Option<Arc<[SkeletonBoneMotion]>>>>,
}

impl AnimationLibrary {
  /// A library of a bank's motions.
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

  /// An animation file's motions.
  pub fn of_omf(file: OmfFile) -> Self {
    Self::new(file.bank)
  }

  /// Parses an animation file's bytes into its motions.
  ///
  /// # Errors
  ///
  /// Returns the parse error.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Ok(Self::of_omf(OmfFile::read_from_bytes(bytes)?))
  }

  /// The partitions its motions play on.
  pub fn get_parts(&self) -> &[SkeletonPart] {
    &self.bank.parts
  }

  /// How many motions it holds.
  pub fn count(&self) -> usize {
    self.decoded.len()
  }

  /// Every motion name, in file order.
  pub fn list_names(&self) -> impl Iterator<Item = &str> {
    self.labels.iter().map(|it| &**it)
  }

  /// The motion of `name`, by its ordinal, looked up unchanged as `ID_Cycle_Safe` does: a name the library lowercased
  /// matches only lowercase.
  pub(crate) fn find(&self, name: &str) -> Option<usize> {
    self.names.get(name).copied()
  }

  /// The name and definition of the motion at `index`.
  pub(crate) fn get_definition(&self, index: usize) -> (&Arc<str>, &SkeletonMotionDefinition) {
    (&self.labels[index], &self.bank.motions[index].definition)
  }

  /// The frames the motion at `index` declares.
  pub(crate) fn get_frames(&self, index: usize) -> u32 {
    self.bank.motions[index].payload.count
  }

  /// The motion at `index` decoded, one run per partition bone, decoded once; `None`, logged once, where its payload
  /// does not match the partitions.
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
