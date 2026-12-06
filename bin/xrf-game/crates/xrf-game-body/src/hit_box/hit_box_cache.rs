use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::hit_box::hit_box_set::HitBoxSet;
use crate::hit_box::skeleton_source::SkeletonSource;

/// The hitbox set of every visual a creature has worn, read through its source the first time one is asked for and
/// kept for the game, and the game material id each bone's material name has. A visual whose skeleton does not read
/// keeps its error, which each creature wearing it reports, so it is not read again. What it holds follows from the
/// game's files alone, never from a step, so it is never digested: any run reads the same.
pub struct HitBoxCache {
  source: Arc<dyn SkeletonSource>,
  sets: BTreeMap<String, Result<Arc<HitBoxSet>, String>>,
  materials: BTreeMap<String, u16>,
}

impl HitBoxCache {
  /// Game material id of a bone material name `GMLib` does not know (`GAMEMTL_NONE_IDX`), which bullets treat as a
  /// material of shoot factor 1.
  pub const NO_MATERIAL: u16 = u16::MAX;

  /// An empty cache reading skeletons through `source`, naming bone materials by the game material ids `materials`
  /// gives.
  pub fn new(source: Arc<dyn SkeletonSource>, materials: BTreeMap<String, u16>) -> Self {
    Self {
      source,
      sets: BTreeMap::new(),
      materials,
    }
  }

  /// Returns the hitbox set of `visual`, read now when it was not yet; the error its skeleton gave when it does not
  /// read.
  ///
  /// # Errors
  ///
  /// Returns why the visual's skeleton does not read.
  pub fn find_or_read(&mut self, visual: &str) -> Result<Arc<HitBoxSet>, String> {
    if !self.sets.contains_key(visual) {
      let read: Result<Arc<HitBoxSet>, String> = Self::read(&*self.source, visual);

      self.sets.insert(String::from(visual), read);
    }

    self.sets[visual].clone()
  }

  /// Reads every one of `visuals` not yet read, each once on the current thread pool, as a game opens with its online
  /// creatures' visuals known.
  pub fn prefetch<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    let unread: BTreeSet<&str> = visuals
      .into_iter()
      .filter(|visual| !self.sets.contains_key(*visual))
      .collect();
    let source: &dyn SkeletonSource = &*self.source;
    let read: Vec<(String, Result<Arc<HitBoxSet>, String>)> = unread
      .into_par_iter()
      .map(|visual| (String::from(visual), Self::read(source, visual)))
      .collect();

    self.sets.extend(read);
  }

  /// Returns the id of the game material named `name`, [`Self::NO_MATERIAL`] for one the library lacks.
  pub fn find_material(&self, name: &str) -> u16 {
    self.materials.get(name).copied().unwrap_or(Self::NO_MATERIAL)
  }

  /// Returns how many visuals were read, and of them how many gave no hitbox set.
  pub fn count(&self) -> (usize, usize) {
    (self.sets.len(), self.sets.values().filter(|set| set.is_err()).count())
  }

  /// Reads the hitbox set of `visual` through `source`.
  fn read(source: &dyn SkeletonSource, visual: &str) -> Result<Arc<HitBoxSet>, String> {
    source
      .read_skeleton(visual)
      .map(|skeleton| Arc::new(HitBoxSet::new(skeleton)))
      .map_err(|error| error.to_string())
  }
}

impl Debug for HitBoxCache {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("HitBoxCache")
      .field("sets", &self.sets.len())
      .field("materials", &self.materials.len())
      .finish()
  }
}
