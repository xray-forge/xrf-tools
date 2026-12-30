use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::{HashMap, HashSet, VecDeque};
use xrf_renderer_contract::{RenderLoadFailure, RenderModel, RenderModelFailure, RenderSceneUpdate};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_streaming::LoadWorkers;

use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::streaming::objects::models::model_load::ModelLoad;
use crate::level::streaming::objects::models::model_reader::ModelReader;
use crate::level::streaming::objects::models::object_model::ObjectModel;

/// Models of a scene's objects by visual and pose, each read once, posted a few per frame, and dropped after a while
/// without use.
///
/// A model the scene refused is neither dropped nor read again.
pub(crate) struct ObjectModels {
  models: HashMap<WorldObjectModel, ObjectModel>,
  /// Posted models without an object, with the time each became unused, oldest first.
  unused: VecDeque<(WorldObjectModel, Instant)>,
  reader: ModelReader,
  handles: ProxyAllocator<RenderModel>,
  /// Models the scene refused.
  refused: Vec<RenderLoadFailure>,
  /// Whether the host covers the picture (`LevelStreaming::set_covered`).
  is_covered: bool,
}

impl ObjectModels {
  /// Most models posted per frame, normally and while the host covers the picture, when a slow frame is not seen.
  const POSTED_PER_FRAME: usize = 16;
  const POSTED_PER_COVERED_FRAME: usize = 128;
  /// Time an unused model is kept, so an object that returns soon, or the first frames of a host, find it already read.
  pub(crate) const UNUSED_GRACE: Duration = Duration::from_secs(30);
  /// Most unused models kept; beyond it the oldest are dropped at once, which bounds the memory of a host whose objects
  /// change often.
  pub(crate) const MOST_UNUSED: usize = 128;
  /// Most unused models dropped per frame, so emptying a scene spreads its cost over several frames.
  pub(crate) const LET_GO_PER_FRAME: usize = 16;

  /// Creates an empty set that reads requested models from `source` on `workers`.
  pub(crate) fn new(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      models: HashMap::new(),
      unused: VecDeque::new(),
      reader: ModelReader::new(Arc::clone(source), workers),
      handles: ProxyAllocator::new(),
      refused: Vec::new(),
      is_covered: false,
    }
  }

  /// Removes every model and its objects from the scene; later requests are read from `source`.
  pub(crate) fn clear(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    source: &Arc<dyn WorldLevelSource>,
    workers: &LoadWorkers,
  ) {
    for model in self.models.values() {
      if let ObjectModel::Posted { handle, .. } = model {
        updates.push(RenderSceneUpdate::RemoveModel(*handle));
        self.handles.free(*handle);
      }
    }

    self.models.clear();
    self.unused.clear();
    self.refused.clear();
    self.reader = ModelReader::new(Arc::clone(source), workers);
  }

  /// Sets the collapse chain level for models requested from now on.
  pub(crate) fn set_detail(&mut self, detail: f32) {
    self.reader.set_detail(detail);
  }

  /// Sets whether the host covers the picture, which raises the number of models posted per frame.
  pub(crate) fn set_covered(&mut self, is_covered: bool) {
    self.is_covered = is_covered;
  }

  /// Returns whether the host covers the picture.
  pub(crate) fn is_covered(&self) -> bool {
    self.is_covered
  }

  /// Requests the model `name` unless it was requested before.
  pub(crate) fn ask(&mut self, name: &WorldObjectModel) {
    if !self.models.contains_key(name) {
      self.models.insert(name.clone(), ObjectModel::Reading);
      self.reader.ask(name.clone());
    }
  }

  /// Requests `names` before the objects that use them arrive, and returns whether any was held unused.
  ///
  /// Such a model is no longer marked unused, so the next [`Self::find_unused`] restarts its grace period.
  pub(crate) fn preload(&mut self, names: &[WorldObjectModel]) -> bool {
    let count: usize = self.unused.len();

    for name in names {
      self.ask(name);
    }

    self.unused.retain(|(unused, _)| !names.contains(unused));

    self.unused.len() < count
  }

  /// Returns the state of `name`, if it was requested.
  pub(crate) fn find(&self, name: &WorldObjectModel) -> Option<&ObjectModel> {
    self.models.get(name)
  }

  /// Posts a few of the models read since the last call, and returns whether there were any.
  pub(crate) fn post(&mut self, updates: &mut Vec<RenderSceneUpdate>) -> bool {
    let limit: usize = match self.is_covered {
      true => Self::POSTED_PER_COVERED_FRAME,
      false => Self::POSTED_PER_FRAME,
    };
    let loads: Vec<ModelLoad> = self.reader.take(limit);
    let is_any: bool = !loads.is_empty();

    for ModelLoad { model, name, skeleton } in loads {
      let handle: ProxyHandle<RenderModel> = self.handles.allocate();

      self.models.insert(
        name,
        ObjectModel::Posted {
          handle,
          sphere: model.sphere,
          skeleton: skeleton.filter(|_| model.skin.is_some()),
          is_settled: false,
        },
      );
      updates.push(RenderSceneUpdate::AddModel { handle, model });
    }

    is_any
  }

  /// Records the models whose textures the scene uploaded or failed.
  pub(crate) fn settle(&mut self, settled: &[ProxyHandle<RenderModel>]) {
    if settled.is_empty() {
      return;
    }

    let settled: HashSet<ProxyHandle<RenderModel>> = settled.iter().copied().collect();

    for model in self.models.values_mut() {
      if let ObjectModel::Posted { handle, is_settled, .. } = model {
        *is_settled |= settled.contains(handle);
      }
    }
  }

  /// Records that the scene refused a model, and returns which; `None` for one dropped since.
  pub(crate) fn refuse(&mut self, failure: RenderModelFailure) -> Option<WorldObjectModel> {
    let (name, model) = self
      .models
      .iter_mut()
      .find(|(_, model)| matches!(model, ObjectModel::Posted { handle, .. } if *handle == failure.handle))?;

    *model = ObjectModel::Refused;
    self.handles.free(failure.handle);
    // The scene does not hold a refused model, and dropping it as unused would forget the refusal.
    self.unused.retain(|(unused, _)| unused != name);
    self.refused.push(RenderLoadFailure {
      name: name.visual.to_string(),
      reason: failure.reason,
    });

    Some(name.clone())
  }

  /// Marks each posted model not in `used` as unused at `now`, and unmarks those used again.
  pub(crate) fn find_unused(&mut self, used: &HashSet<&WorldObjectModel>, now: Instant) {
    self.unused.retain(|(name, _)| !used.contains(name));

    let noted: HashSet<&WorldObjectModel> = self.unused.iter().map(|(name, _)| name).collect();
    let found: Vec<WorldObjectModel> = self
      .models
      .iter()
      .filter(|(name, model)| {
        matches!(model, ObjectModel::Posted { .. }) && !used.contains(name) && !noted.contains(name)
      })
      .map(|(name, _)| name.clone())
      .collect();

    self.unused.extend(found.into_iter().map(|name| (name, now)));
  }

  /// Removes from the scene, oldest first and at most [`Self::LET_GO_PER_FRAME`], the models unused for
  /// [`Self::UNUSED_GRACE`] by `now` or beyond [`Self::MOST_UNUSED`].
  ///
  /// An object that needs one later reads it again.
  pub(crate) fn let_go_unused(&mut self, updates: &mut Vec<RenderSceneUpdate>, now: Instant) {
    for _ in 0..Self::LET_GO_PER_FRAME {
      let is_due: bool = self.unused.len() > Self::MOST_UNUSED
        || self
          .unused
          .front()
          .is_some_and(|(_, since)| now.saturating_duration_since(*since) >= Self::UNUSED_GRACE);
      let Some((name, _)) = is_due.then(|| self.unused.pop_front()).flatten() else {
        break;
      };

      if let Some(ObjectModel::Posted { handle, .. }) = self.models.remove(&name) {
        updates.push(RenderSceneUpdate::RemoveModel(handle));
        self.handles.free(handle);
      }
    }
  }

  /// Returns whether every requested model was posted or failed.
  pub(crate) fn is_done(&self) -> bool {
    self.reader.is_done()
  }

  /// Counts the models posted or failed, and the models requested so far.
  pub(crate) fn count(&self) -> (u32, u32) {
    (self.reader.count_read(), self.reader.get_total())
  }

  /// Lists the unreadable visuals and the models the scene refused so far.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    let mut failures: Vec<RenderLoadFailure> = self.reader.list_failures();

    failures.extend_from_slice(&self.refused);

    failures
  }
}
