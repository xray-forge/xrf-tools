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

/// The models a scene's objects stand as, by visual and pose: each read once, posted a few a frame, and let go once
/// no object has stood as it for a while. One the scene refused is neither let go nor read again.
pub(crate) struct ObjectModels {
  models: HashMap<WorldObjectModel, ObjectModel>,
  /// Posted models no object stands as, each with when it was found so, oldest first.
  unused: VecDeque<(WorldObjectModel, Instant)>,
  reader: ModelReader,
  handles: ProxyAllocator<RenderModel>,
  /// Models the scene refused.
  refused: Vec<RenderLoadFailure>,
  /// Whether the host covers the picture (`LevelStreaming::set_covered`).
  is_covered: bool,
}

impl ObjectModels {
  /// Most models posted a frame, and most while the host covers the picture, when the scene's cost of taking them in
  /// shows nowhere.
  const POSTED_PER_FRAME: usize = 16;
  const POSTED_PER_COVERED_FRAME: usize = 128;
  /// How long an unused model is kept: an object a host takes out and puts back soon finds its model still read, and a
  /// model read ahead is claimed by the host's first frames.
  pub(crate) const UNUSED_GRACE: Duration = Duration::from_secs(30);
  /// Most unused models kept within their grace; past it the oldest leave at once, so a host whose objects churn holds
  /// a bounded set of models it does not draw.
  pub(crate) const MOST_UNUSED: usize = 128;
  /// Most unused models let go a frame, so a host emptying a scene frees its models over a few frames rather than all
  /// in one.
  pub(crate) const LET_GO_PER_FRAME: usize = 16;

  /// No models yet, those asked for read from `source` on `workers`.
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

  /// Removes every model from the scene with the objects standing as it, and reads those asked for from now on from
  /// `source`.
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

  /// Packs models asked for from now on at `detail` down their collapse chains.
  pub(crate) fn set_detail(&mut self, detail: f32) {
    self.reader.set_detail(detail);
  }

  /// Says whether the host covers the picture, which raises how many models a frame posts.
  pub(crate) fn set_covered(&mut self, is_covered: bool) {
    self.is_covered = is_covered;
  }

  /// Reads `name` unless it was asked for before.
  pub(crate) fn ask(&mut self, name: &WorldObjectModel) {
    if !self.models.contains_key(name) {
      self.models.insert(name.clone(), ObjectModel::Reading);
      self.reader.ask(name.clone());
    }
  }

  /// Reads `names` ahead of the objects that will stand as them, and returns whether any was held unused: it is no
  /// longer, so the next [`Self::find_unused`] starts its grace afresh.
  pub(crate) fn preload(&mut self, names: &[WorldObjectModel]) -> bool {
    let count: usize = self.unused.len();

    for name in names {
      self.ask(name);
    }

    self.unused.retain(|(unused, _)| !names.contains(unused));

    self.unused.len() < count
  }

  /// The state of `name`, once asked for.
  pub(crate) fn find(&self, name: &WorldObjectModel) -> Option<&ObjectModel> {
    self.models.get(name)
  }

  /// Posts a few of the models read since, and returns whether there were any.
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
        },
      );
      updates.push(RenderSceneUpdate::AddModel { handle, model });
    }

    is_any
  }

  /// Takes the scene's word that it refused a model, and returns which; `None` for one let go since.
  pub(crate) fn refuse(&mut self, failure: RenderModelFailure) -> Option<WorldObjectModel> {
    let (name, model) = self
      .models
      .iter_mut()
      .find(|(_, model)| matches!(model, ObjectModel::Posted { handle, .. } if *handle == failure.handle))?;

    *model = ObjectModel::Refused;
    self.handles.free(failure.handle);
    // Out of the scene already, it has no grace to wait out: letting it go would forget that it was refused.
    self.unused.retain(|(unused, _)| unused != name);
    self.refused.push(RenderLoadFailure {
      name: name.visual.to_string(),
      reason: failure.reason,
    });

    Some(name.clone())
  }

  /// Notes at `now` each posted model that is not among `used`, and forgets those used again.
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

  /// Takes out of the scene, oldest first and at most [`Self::LET_GO_PER_FRAME`], each model unused for
  /// [`Self::UNUSED_GRACE`] by `now` or past [`Self::MOST_UNUSED`]; an object wanting it later reads it again.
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

  /// Whether every model asked for was posted or could not be read.
  pub(crate) fn is_done(&self) -> bool {
    self.reader.is_done()
  }

  /// How many models were posted or failed, and how many were asked for so far.
  pub(crate) fn count(&self) -> (u32, u32) {
    (self.reader.count_read(), self.reader.get_total())
  }

  /// The visuals that could not be read and the models the scene refused so far.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    let mut failures: Vec<RenderLoadFailure> = self.reader.list_failures();

    failures.extend_from_slice(&self.refused);

    failures
  }
}
