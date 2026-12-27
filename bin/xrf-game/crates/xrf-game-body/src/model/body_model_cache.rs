use std::any::Any;
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_serialization::StateResources;
use xrf_job::ReadAhead;
use xrf_job::parallel::ThreadPool;

use crate::model::body_model::BodyModel;
use crate::model::skeleton_source::SkeletonSource;

/// Body models of the visuals that creatures wear, each read once and kept for the game, and the game material ids of
/// the bone materials.
///
/// A model is read when a creature first needs it, or earlier on the pool. A visual whose skeleton cannot be read keeps
/// its error and is not read again. The cache is never digested, because it follows from the game's files alone and not
/// from when a read ran.
pub struct BodyModelCache {
  models: ReadAhead<Result<Arc<BodyModel>, String>>,
  materials: BTreeMap<String, u16>,
}

impl BodyModelCache {
  /// Material id of a bone material that the game material library lacks (`GAMEMTL_NONE_IDX`). Bullets treat it as a
  /// material of shoot factor 1.
  pub const NO_MATERIAL: u16 = u16::MAX;

  /// Creates an empty cache that reads skeletons through `source`. `materials` gives the game material id of each name.
  /// Without a pool it reads nothing ahead.
  pub fn new(source: Arc<dyn SkeletonSource>, materials: BTreeMap<String, u16>) -> Self {
    Self {
      models: ReadAhead::new(move |visual: &str| Self::read(&*source, visual)),
      materials,
    }
  }

  /// Sets the pool on which the cache reads ahead.
  #[must_use]
  pub fn with_pool(self, pool: Arc<ThreadPool>) -> Self {
    Self {
      models: self.models.with_pool(pool),
      ..self
    }
  }

  /// Returns the body model of `visual`, from a finished read ahead or read now.
  ///
  /// # Errors
  ///
  /// Returns the reason why the visual's skeleton cannot be read.
  pub fn find_or_read(&mut self, visual: &str) -> Result<Arc<BodyModel>, String> {
    self.models.find_or_read(visual).clone()
  }

  /// Reads each of `visuals` that is new to the cache, on the current thread pool. A game calls it at its start with
  /// the visuals of its online creatures.
  pub fn prefetch<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.models.read_all(visuals);
  }

  /// Starts to read each new one of `visuals` on the cache's pool, for creatures that will come online soon.
  pub fn read_ahead<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.models.read_ahead(visuals);
  }

  /// Replaces the source, and removes every body model and pending read of the old one. The material ids and the pool
  /// stay.
  pub fn set_source(&mut self, source: Arc<dyn SkeletonSource>) {
    self.models.set_read(move |visual: &str| Self::read(&*source, visual));
  }

  /// Removes every body model and pending read. The source, the material ids and the pool stay.
  pub fn clear(&mut self) {
    self.models.clear();
  }

  /// Returns the id of the game material named `name`, or [`Self::NO_MATERIAL`] for one the library lacks.
  pub fn find_material(&self, name: &str) -> u16 {
    self.materials.get(name).copied().unwrap_or(Self::NO_MATERIAL)
  }

  /// Returns how many visuals were needed, and how many of them gave no body model.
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
  /// Finds a body model by its visual, and reads it now when no creature wore it yet.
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
