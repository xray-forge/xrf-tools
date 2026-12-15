use std::any::Any;
use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::StateResources;
use xrf_job::ReadAhead;
use xrf_job::parallel::ThreadPool;

use crate::hit_box::hit_box_set::HitBoxSet;
use crate::hit_box::skeleton_source::SkeletonSource;

/// The hitbox set of every visual a creature has worn, read through its source once, ahead on the game's pool when
/// asked or the first time one is needed, and kept for the game, and the game material id each bone's material name
/// has. A visual whose skeleton does not read keeps its error, which each creature wearing it reports, so it is not
/// read again. What it holds follows from the game's files alone, never from a step or when a read ran, so it is never
/// digested: any run reads the same.
pub struct HitBoxCache {
  sets: ReadAhead<Result<Arc<HitBoxSet>, String>>,
  materials: BTreeMap<String, u16>,
}

impl HitBoxCache {
  /// Game material id of a bone material name `GMLib` does not know (`GAMEMTL_NONE_IDX`), which bullets treat as a
  /// material of shoot factor 1.
  pub const NO_MATERIAL: u16 = u16::MAX;

  /// An empty cache reading skeletons through `source`, naming bone materials by the game material ids `materials`
  /// gives, reading nothing ahead until given a pool.
  pub fn new(source: Arc<dyn SkeletonSource>, materials: BTreeMap<String, u16>) -> Self {
    Self {
      sets: ReadAhead::new(move |visual: &str| Self::read(&*source, visual)),
      materials,
    }
  }

  /// The same cache reading ahead on `pool`.
  #[must_use]
  pub fn with_pool(self, pool: Arc<ThreadPool>) -> Self {
    Self {
      sets: self.sets.with_pool(pool),
      ..self
    }
  }

  /// Returns the hitbox set of `visual`, its read ahead's when that ended, else read now; the error its skeleton gave
  /// when it does not read.
  ///
  /// # Errors
  ///
  /// Returns why the visual's skeleton does not read.
  pub fn find_or_read(&mut self, visual: &str) -> Result<Arc<HitBoxSet>, String> {
    self.sets.find_or_read(visual).clone()
  }

  /// Reads every one of `visuals` not yet read, each once on the current thread pool, as a game opens with its online
  /// creatures' visuals known.
  pub fn prefetch<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.sets.read_all(visuals);
  }

  /// Starts reading each of `visuals` not yet read on the cache's pool, for creatures soon to come online.
  pub fn read_ahead<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.sets.read_ahead(visuals);
  }

  /// Reads skeletons through `source` from here, forgetting every hitbox set and read ahead of the source before and
  /// keeping the material ids and the pool, as a new cache over `source` holds nothing.
  pub fn set_source(&mut self, source: Arc<dyn SkeletonSource>) {
    self.sets.set_read(move |visual: &str| Self::read(&*source, visual));
  }

  /// Forgets every hitbox set read and every read ahead, keeping the source and the material ids, as a new cache over
  /// them holds nothing.
  pub fn clear(&mut self) {
    self.sets.clear();
  }

  /// Returns the id of the game material named `name`, [`Self::NO_MATERIAL`] for one the library lacks.
  pub fn find_material(&self, name: &str) -> u16 {
    self.materials.get(name).copied().unwrap_or(Self::NO_MATERIAL)
  }

  /// Returns how many visuals were needed, and of them how many gave no hitbox set.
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
      .field("sets", &self.sets)
      .field("materials", &self.materials.len())
      .finish()
  }
}

impl StateResources for HitBoxCache {
  /// Finds a hitbox set by its visual, read now when no creature wore it yet.
  fn find(&mut self, kind: &'static str, key: &str) -> XrfResult<Arc<dyn Any + Send + Sync>> {
    if kind != HitBoxSet::KIND {
      return Err(XrfError::unsupported(format!("Hitbox sets give no {kind}")));
    }

    self
      .find_or_read(key)
      .map(|set| set as Arc<dyn Any + Send + Sync>)
      .map_err(XrfError::not_found)
  }
}
