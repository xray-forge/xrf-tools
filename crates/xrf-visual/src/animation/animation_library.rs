use std::sync::{Arc, OnceLock};

use xrf_collections::HashMap;
use xrf_skeleton::{Clip, ClipMask, ClipSet, ClipTrack, ClipTrackSource};

/// Clips of one animation file or one visual, parsed once and shared by every skeleton that plays them.
///
/// Each clip's keys are read the first time it plays.
pub struct AnimationLibrary {
  clips: Vec<Arc<Clip>>,
  masks: Vec<ClipMask>,
  bones: Vec<String>,
  source: Box<dyn ClipTrackSource>,
  /// Index of each clip by its lowercased name, the first of a name winning, as `motions_value::load` keys them.
  names: HashMap<String, usize>,
  /// Tracks of each clip, read on first play; `None` for a clip whose keys cannot be read.
  tracks: Vec<OnceLock<Option<Arc<[ClipTrack]>>>>,
}

impl AnimationLibrary {
  /// Creates a library of the clips of `set`, without reading their keys.
  pub fn new(set: ClipSet) -> Self {
    let mut names: HashMap<String, usize> = HashMap::with_capacity(set.clips.len());

    for (index, clip) in set.clips.iter().enumerate() {
      names.entry(clip.name.to_lowercase()).or_insert(index);
    }

    Self {
      tracks: set.clips.iter().map(|_| OnceLock::new()).collect(),
      clips: set.clips.into_iter().map(Arc::new).collect(),
      masks: set.masks,
      bones: set.bones,
      source: set.tracks,
      names,
    }
  }

  /// Returns the parts of the body that the clips play on.
  pub fn get_masks(&self) -> &[ClipMask] {
    &self.masks
  }

  /// Returns the name of the bone that each track moves.
  pub(crate) fn get_bones(&self) -> &[String] {
    &self.bones
  }

  /// Returns the number of clips.
  pub fn count(&self) -> usize {
    self.clips.len()
  }

  /// Returns every clip name, in file order.
  pub fn list_names(&self) -> impl Iterator<Item = &str> {
    self.clips.iter().map(|clip| clip.name.as_str())
  }

  /// Finds the index of a clip by name.
  ///
  /// Names are stored in lowercase and `name` is compared unchanged, so only a lowercase query matches, as in
  /// `ID_Cycle_Safe`.
  pub(crate) fn find(&self, name: &str) -> Option<usize> {
    self.names.get(name).copied()
  }

  /// Returns the clip at `index`.
  pub(crate) fn get_clip(&self, index: usize) -> &Arc<Clip> {
    &self.clips[index]
  }

  /// Returns the tracks of the clip at `index`, one for each of [`Self::get_bones`], reading them on the first call.
  ///
  /// Returns `None`, logged once, when they cannot be read.
  pub(crate) fn read_tracks(&self, index: usize) -> Option<Arc<[ClipTrack]>> {
    self.tracks[index]
      .get_or_init(|| {
        self
          .source
          .read_tracks(index)
          .inspect_err(|error| {
            log::warn!("Motion '{}' cannot be played: {error}", self.clips[index].name);
          })
          .ok()
          .map(Arc::from)
      })
      .clone()
  }
}
