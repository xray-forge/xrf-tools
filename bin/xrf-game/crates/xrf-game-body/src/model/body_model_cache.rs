use std::any::Any;
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::StateResources;
use xrf_job::ReadAhead;
use xrf_job::parallel::ThreadPool;

use crate::model::body_model::BodyModel;
use crate::model::skeleton_source::SkeletonSource;

/// The body model of every visual a creature has worn, read through its source once, ahead on the game's pool when
/// asked or the first time one is needed, and kept for the game, and the game material id each bone's material name
/// has. A visual whose skeleton does not read keeps its error, which each creature wearing it reports, so it is not
/// read again. What it holds follows from the game's files alone, never from a step or when a read ran, so it is never
/// digested: any run reads the same.
pub struct BodyModelCache {
  models: ReadAhead<Result<Arc<BodyModel>, String>>,
  materials: BTreeMap<String, u16>,
}

impl BodyModelCache {
  /// Game material id of a bone material name `GMLib` does not know (`GAMEMTL_NONE_IDX`), which bullets treat as a
  /// material of shoot factor 1.
  pub const NO_MATERIAL: u16 = u16::MAX;

  /// An empty cache reading skeletons through `source`, naming bone materials by the game material ids `materials`
  /// gives, reading nothing ahead until given a pool.
  pub fn new(source: Arc<dyn SkeletonSource>, materials: BTreeMap<String, u16>) -> Self {
    Self {
      models: ReadAhead::new(move |visual: &str| Self::read(&*source, visual)),
      materials,
    }
  }

  /// The same cache reading ahead on `pool`.
  #[must_use]
  pub fn with_pool(self, pool: Arc<ThreadPool>) -> Self {
    Self {
      models: self.models.with_pool(pool),
      ..self
    }
  }

  /// Returns the body model of `visual`, its read ahead's when that ended, else read now; the error its skeleton gave
  /// when it does not read.
  ///
  /// # Errors
  ///
  /// Returns why the visual's skeleton does not read.
  pub fn find_or_read(&mut self, visual: &str) -> Result<Arc<BodyModel>, String> {
    self.models.find_or_read(visual).clone()
  }

  /// Reads every one of `visuals` not yet read, each once on the current thread pool, as a game opens with its online
  /// creatures' visuals known.
  pub fn prefetch<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.models.read_all(visuals);
  }

  /// Starts reading each of `visuals` not yet read on the cache's pool, for creatures soon to come online.
  pub fn read_ahead<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.models.read_ahead(visuals);
  }

  /// Reads skeletons through `source` from here, forgetting every body model and read ahead of the source before and
  /// keeping the material ids and the pool, as a new cache over `source` holds nothing.
  pub fn set_source(&mut self, source: Arc<dyn SkeletonSource>) {
    self.models.set_read(move |visual: &str| Self::read(&*source, visual));
  }

  /// Forgets every body model read and every read ahead, keeping the source and the material ids, as a new cache over
  /// them holds nothing.
  pub fn clear(&mut self) {
    self.models.clear();
  }

  /// Returns the id of the game material named `name`, [`Self::NO_MATERIAL`] for one the library lacks.
  pub fn find_material(&self, name: &str) -> u16 {
    self.materials.get(name).copied().unwrap_or(Self::NO_MATERIAL)
  }

  /// Returns how many visuals were needed, and of them how many gave no body model.
  pub fn count(&self) -> (usize, usize) {
    (
      self.models.len(),
      self.models.values().filter(|model| model.is_err()).count(),
    )
  }

  /// Reads the body model of `visual` through `source`.
  fn read(source: &dyn SkeletonSource, visual: &str) -> Result<Arc<BodyModel>, String> {
    source
      .read_skeleton(visual)
      .map(|skeleton| {
        let model: BodyModel = BodyModel::new(skeleton);

        if let Err(error) = model.get_ragdoll() {
          log::warn!("Creatures wearing '{visual}' never fall limp: {error}");
        }

        Arc::new(model)
      })
      .map_err(|error| error.to_string())
  }
}

impl Debug for BodyModelCache {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("BodyModelCache")
      .field("models", &self.models)
      .field("materials", &self.materials.len())
      .finish()
  }
}

impl StateResources for BodyModelCache {
  /// Finds a body model by its visual, read now when no creature wore it yet.
  fn find(&mut self, kind: &'static str, key: &str) -> XrfResult<Arc<dyn Any + Send + Sync>> {
    if kind != BodyModel::KIND {
      return Err(XrfError::unsupported(format!("Body models give no {kind}")));
    }

    self
      .find_or_read(key)
      .map(|model| model as Arc<dyn Any + Send + Sync>)
      .map_err(XrfError::not_found)
  }
}
