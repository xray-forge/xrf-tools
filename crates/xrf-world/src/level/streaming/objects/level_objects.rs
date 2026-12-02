use std::collections::HashMap;
use std::iter::Peekable;
use std::sync::Arc;
use std::time::Instant;
use std::vec::Drain;

use xrf_math::glam::Mat4;
use xrf_renderer::{
  LoaderReceiver, RenderLevelSpawn, RenderLoadFailure, RenderModelFailure, RenderSceneUpdate, RenderSpawnLighting,
  RenderSpawnObject, RenderWorkers, StaticModelMobility, StaticModelPlace, StaticModelProxy, StaticObjectProxy,
  StaticObjectTransform, take_answer,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;
use crate::level::streaming::objects::lighting::estimate_ask::EstimateAsk;
use crate::level::streaming::objects::lighting::object_estimate::ObjectEstimate;
use crate::level::streaming::objects::lighting::object_estimates::ObjectEstimates;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::model_load::ModelLoad;
use crate::level::streaming::objects::models::model_name::ModelName;
use crate::level::streaming::objects::models::model_reader::ModelReader;
use crate::level::streaming::objects::models::object_model::ObjectModel;
use crate::level::streaming::objects::object_origin::ObjectOrigin;
use crate::level::streaming::objects::wanted_object::WantedObject;
use crate::level::streaming::spawn_filter::SpawnFilter;

/// Scene objects by key from one origin: the level's spawn, read once, or a host's provider, read each frame. Each
/// visual and pose is read once and posted as a model. An object is placed once its model is in, its lighting settled
/// and its group shown, and removed when unwanted or hidden. Hosted objects get estimated lighting; spawned ones use
/// the level source's.
pub(crate) struct LevelObjects {
  source: Arc<dyn WorldLevelSource>,
  workers: RenderWorkers,
  origin: ObjectOrigin,
  /// Objects the origin wants, keys ascending.
  wanted: Vec<WantedObject>,
  /// Buffer the next wanted list is merged into and swapped with, so merges stop allocating once grown.
  merged: Vec<WantedObject>,
  /// Every model wanted so far, by visual and pose.
  // todo: let a model go once no wanted object stands as it; it stays posted until the scene clears, so a provider
  // whose objects come and go only grows it.
  models: HashMap<ModelName, ObjectModel>,
  reader: ModelReader,
  /// Level source lighting of its spawned objects by index, from model batches.
  spawn_lighting: HashMap<u32, RenderSpawnLighting>,
  model_handles: ProxyAllocator<StaticModelProxy>,
  object_handles: ProxyAllocator<StaticObjectProxy>,
  /// Spawn groups hidden from the scene.
  hidden_groups: HiddenSpawnGroups,
  /// Individually hidden objects by pick name, ascending.
  hidden_objects: Vec<u32>,
  /// Models the scene refused, which no object uses.
  failed_models: Vec<RenderLoadFailure>,
  /// Whether a change may place or remove an object, so a pass over the wanted list is due.
  is_unsettled: bool,
}

impl LevelObjects {
  /// Maximum models posted per frame.
  const MODELS_PER_FRAME: usize = 16;

  /// Starts reading the level's spawn from `source` on the workers.
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    Self {
      origin: Self::read_spawn(&source, workers),
      reader: ModelReader::new(Arc::clone(&source), workers),
      workers: workers.clone(),
      wanted: Vec::new(),
      merged: Vec::new(),
      models: HashMap::new(),
      spawn_lighting: HashMap::new(),
      model_handles: ProxyAllocator::new(),
      object_handles: ProxyAllocator::new(),
      hidden_groups: HiddenSpawnGroups::default(),
      hidden_objects: Vec::new(),
      failed_models: Vec::new(),
      is_unsettled: false,
      source,
    }
  }

  /// Reads the level's spawned objects on the workers.
  fn read_spawn(source: &Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> ObjectOrigin {
    let (sender, receiver) = LoaderReceiver::channel();
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);

    workers.spawn(move || {
      let spawn: Option<RenderLevelSpawn> = reader
        .read_spawn()
        .inspect_err(|error| log::warn!("The level's spawned objects cannot be drawn: {error}"))
        .ok();

      let _ = sender.send(spawn);
    });

    ObjectOrigin::Spawn(Some(receiver))
  }

  /// Places what `provider` returns from the next frame instead of the current objects; every model is dropped and read
  /// again as the provider names it.
  pub(crate) fn set_provider(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    provider: Arc<dyn WorldObjectProvider>,
  ) {
    self.clear(updates, animation);
    self.origin = ObjectOrigin::Host {
      provider,
      revision: None,
      read: Vec::new(),
      transforms: Vec::new(),
      estimates: ObjectEstimates::start(&self.source, &self.workers),
    };
  }

  /// Reloads every model and object position from `source`, a newer source of the same level: current objects go with
  /// the next posts, and the spawn or provider is read again in full.
  pub(crate) fn reload(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    source: Arc<dyn WorldLevelSource>,
  ) {
    self.source = source;
    self.clear(updates, animation);
    self.origin = match std::mem::replace(&mut self.origin, ObjectOrigin::Spawn(None)) {
      ObjectOrigin::Spawn(_) => Self::read_spawn(&self.source, &self.workers),
      ObjectOrigin::Host {
        provider,
        read,
        transforms,
        ..
      } => ObjectOrigin::Host {
        provider,
        revision: None,
        read,
        transforms,
        estimates: ObjectEstimates::start(&self.source, &self.workers),
      },
    };
  }

  /// Removes every model and its objects from the scene, and forgets what was wanted and read.
  fn clear(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation) {
    for object in &mut self.wanted {
      if let Some(handle) = object.standing.take() {
        Self::let_go(&mut self.object_handles, animation, handle);
      }
    }

    for model in self.models.values() {
      if let ObjectModel::Posted { handle, .. } = model {
        updates.push(RenderSceneUpdate::RemoveModel(*handle));
        self.model_handles.free(*handle);
      }
    }

    self.wanted.clear();
    self.models.clear();
    self.spawn_lighting.clear();
    self.failed_models.clear();
    self.reader = ModelReader::new(Arc::clone(&self.source), &self.workers);
  }

  /// Returns whether the origin answered, every visual was read or failed, and every hosted object's lighting is
  /// estimated.
  pub(crate) fn is_done(&self) -> bool {
    let is_read: bool = match &self.origin {
      ObjectOrigin::Spawn(reading) => reading.is_none(),
      ObjectOrigin::Host {
        revision, estimates, ..
      } => revision.is_some() && estimates.is_idle(),
    };

    is_read && self.reader.is_done()
  }

  /// Lists unreadable visuals and refused models so far.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    let mut failures: Vec<RenderLoadFailure> = self.reader.list_failures();

    failures.extend_from_slice(&self.failed_models);

    failures
  }

  /// Forgets each model the scene refused, with its objects, and records it as failed so no object uses it again.
  pub(crate) fn forget_failed_models(&mut self, animation: &mut LevelAnimation, failures: Vec<RenderModelFailure>) {
    for failure in failures {
      let Some((name, model)) = self
        .models
        .iter_mut()
        .find(|(_, model)| matches!(model, ObjectModel::Posted { handle, .. } if *handle == failure.handle))
      else {
        continue;
      };

      *model = ObjectModel::Refused;
      self.model_handles.free(failure.handle);

      for object in self.wanted.iter_mut().filter(|object| object.model == *name) {
        if let Some(handle) = object.standing.take() {
          Self::let_go(&mut self.object_handles, animation, handle);
        }
      }

      self.failed_models.push(RenderLoadFailure {
        name: name.visual.to_string(),
        reason: failure.reason,
      });
    }
  }

  /// Posts this frame's changes: the origin's current wants, a few finished models, estimated lighting, and objects
  /// placed or removed per these and `hidden`.
  pub(crate) fn stream(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    now: Instant,
    hidden: SpawnFilter<'_>,
  ) {
    self.read_origin(updates, animation, now);
    self.take_models(updates);
    self.take_estimates();

    if self.hidden_groups != hidden.groups || self.hidden_objects != hidden.objects {
      self.hidden_groups = hidden.groups;
      self.hidden_objects.clear();
      self.hidden_objects.extend_from_slice(hidden.objects);
      self.is_unsettled = true;
    }

    if std::mem::take(&mut self.is_unsettled) {
      self.settle(updates, animation);
    }
  }

  /// Takes the spawn once read, or reads the provider and merges changes, then applies this frame's movable transforms.
  /// All transform updates post in one batch.
  fn read_origin(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation, now: Instant) {
    let mut updated: Vec<StaticObjectTransform> = Vec::new();

    match &mut self.origin {
      ObjectOrigin::Spawn(reading) => {
        if let Some(spawn) = take_answer(reading, "spawn").flatten() {
          self.want_spawn(spawn);
        }
      }
      ObjectOrigin::Host {
        provider,
        revision,
        read,
        ..
      } => {
        read.clear();

        if let WorldObjectRead::Changed { revision: changed } = provider.read(now, *revision, read) {
          *revision = Some(changed);
          self.merge(updates, animation, &mut updated);
        }

        self.read_transforms(now, &mut updated);
      }
    }

    if !updated.is_empty() {
      updates.push(RenderSceneUpdate::UpdateTransforms(updated));
    }
  }

  /// Applies this frame's provider transforms to movable objects, placed or not; static objects and unknown keys are
  /// ignored.
  fn read_transforms(&mut self, now: Instant, updated: &mut Vec<StaticObjectTransform>) {
    let Self { origin, wanted, .. } = self;
    let ObjectOrigin::Host {
      provider, transforms, ..
    } = origin
    else {
      return;
    };

    transforms.clear();
    provider.read_transforms(now, transforms);

    for WorldHostTransform {
      key,
      transform,
      is_teleport,
    } in transforms.drain(..)
    {
      let Ok(index) = wanted.binary_search_by_key(&key, |object| object.key) else {
        continue;
      };

      Self::update_transform(&mut wanted[index], transform, is_teleport, updated);
    }
  }

  /// Sets a movable object's transform, posting the update when placed; static objects are ignored.
  // todo: carry a skinned movable object's skeleton with its transform updates, whose bones' segments stay where it
  // first stood, and pose each movable object by its own motion rather than the scene's one pose.
  fn update_transform(
    object: &mut WantedObject,
    transform: Mat4,
    is_teleport: bool,
    updated: &mut Vec<StaticObjectTransform>,
  ) {
    if object.place.mobility != StaticModelMobility::Movable || object.place.transform == transform {
      return;
    }

    object.place.transform = transform;

    if let Some(handle) = object.standing {
      updated.push(StaticObjectTransform {
        handle,
        transform,
        is_teleport,
      });
    }
  }

  /// Wants every spawn object, keyed by index, and reads its visuals in order.
  fn want_spawn(&mut self, spawn: RenderLevelSpawn) {
    // A spawned object poses by its visual's own `idle`.
    let names: Vec<ModelName> = spawn
      .visuals
      .iter()
      .map(|name| ModelName {
        visual: Arc::from(name.as_str()),
        pose: None,
      })
      .collect();

    self.reader.set_detail(spawn.detail);

    for name in &names {
      if !self.models.contains_key(name) {
        self.models.insert(name.clone(), ObjectModel::Reading);
        self.reader.ask(name.clone());
      }
    }

    self.wanted = spawn
      .objects
      .iter()
      .filter_map(|object: &RenderSpawnObject| {
        Some(WantedObject {
          key: WorldObjectKey::new(u64::from(object.index)),
          model: names.get(object.visual as usize)?.clone(),
          place: StaticModelPlace {
            object: object.index,
            transform: Mat4::from_cols_array(&object.transform),
            lighting: None,
            group: object.group.get_index(),
            mobility: StaticModelMobility::Static,
          },
          lighting: ObjectLighting::Unsettled,
          standing: None,
        })
      })
      .collect();
    self.wanted.sort_by_key(|object| object.key);
    self.is_unsettled = true;
  }

  /// Merges the provider's objects into the wanted list in one ascending walk: missing keys are removed, new ones
  /// wanted and read, transform-only changes of movable objects go to `updated`, and other changes re-place the object.
  fn merge(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    updated: &mut Vec<StaticObjectTransform>,
  ) {
    let Self {
      origin,
      wanted,
      merged,
      models,
      reader,
      object_handles,
      is_unsettled,
      ..
    } = self;
    let ObjectOrigin::Host { read, .. } = origin else {
      return;
    };
    let mut release = |object: WantedObject, is_unsettled: &mut bool| {
      if let Some(handle) = object.standing {
        Self::take_out(object_handles, animation, updates, handle);
      }

      *is_unsettled = true;
    };
    let mut before: Peekable<Drain<'_, WantedObject>> = wanted.drain(..).peekable();

    merged.clear();

    for hosted in read.drain(..) {
      while let Some(gone) = before.next_if(|object| object.key < hosted.key) {
        release(gone, is_unsettled);
      }

      match before.next_if(|object| object.key == hosted.key) {
        Some(same) if Self::is_unchanged(&same, &hosted) => merged.push(same),
        Some(mut same) if Self::is_transform_changed(&same, &hosted) => {
          Self::update_transform(&mut same, hosted.transform, false, updated);
          merged.push(same);
        }
        same => {
          if let Some(same) = same {
            release(same, is_unsettled);
          }

          let group: u32 = Self::get_group_index(&hosted);
          let model: ModelName = ModelName {
            visual: hosted.visual,
            pose: hosted.pose,
          };

          if !models.contains_key(&model) {
            models.insert(model.clone(), ObjectModel::Reading);
            reader.ask(model.clone());
          }

          *is_unsettled = true;
          merged.push(WantedObject {
            key: hosted.key,
            place: StaticModelPlace {
              object: hosted.pick,
              transform: hosted.transform,
              lighting: None,
              group,
              mobility: hosted.mobility.into(),
            },
            model,
            lighting: ObjectLighting::Unsettled,
            standing: None,
          });
        }
      }
    }

    for gone in before {
      release(gone, is_unsettled);
    }

    std::mem::swap(wanted, merged);
  }

  /// Returns whether a wanted object still matches the provider: same visual, pose, transform, group and mobility.
  fn is_unchanged(object: &WantedObject, hosted: &WorldHostObject) -> bool {
    Self::is_same_but_place(object, hosted) && object.place.transform == hosted.transform
  }

  /// Returns whether a movable wanted object differs from the provider only in transform, which takes a transform
  /// update.
  fn is_transform_changed(object: &WantedObject, hosted: &WorldHostObject) -> bool {
    object.place.mobility == StaticModelMobility::Movable && Self::is_same_but_place(object, hosted)
  }

  /// Returns whether a wanted object matches the provider's visual, pose, pick, group and mobility.
  fn is_same_but_place(object: &WantedObject, hosted: &WorldHostObject) -> bool {
    (Arc::ptr_eq(&object.model.visual, &hosted.visual) || object.model.visual == hosted.visual)
      && object.model.pose == hosted.pose
      && object.place.object == hosted.pick
      && object.place.group == Self::get_group_index(hosted)
      && object.place.mobility == StaticModelMobility::from(hosted.mobility)
  }

  /// Returns a hosted object's visibility group index, from one; zero, always shown, without a spawn group.
  fn get_group_index(hosted: &WorldHostObject) -> u32 {
    hosted.group.map_or(0, |group| group.get_index())
  }

  /// Drops a placed object's handle and stops posing it when the scene removes it implicitly, with its model or never
  /// having taken it.
  fn let_go(
    handles: &mut ProxyAllocator<StaticObjectProxy>,
    animation: &mut LevelAnimation,
    handle: ProxyHandle<StaticObjectProxy>,
  ) {
    animation.remove(handle);
    handles.free(handle);
  }

  /// Drops a placed object and tells the scene to remove it.
  fn take_out(
    handles: &mut ProxyAllocator<StaticObjectProxy>,
    animation: &mut LevelAnimation,
    updates: &mut Vec<RenderSceneUpdate>,
    handle: ProxyHandle<StaticObjectProxy>,
  ) {
    Self::let_go(handles, animation, handle);
    updates.push(RenderSceneUpdate::RemoveObject(handle));
  }

  /// Posts a few finished models per frame, keeping the lighting their batches carry for spawn objects.
  fn take_models(&mut self, updates: &mut Vec<RenderSceneUpdate>) {
    let mut lighting: Vec<RenderSpawnLighting> = Vec::new();
    let loads: Vec<ModelLoad> = self.reader.take(Self::MODELS_PER_FRAME, &mut lighting);

    self
      .spawn_lighting
      .extend(lighting.into_iter().map(|lit| (lit.object, lit)));

    for ModelLoad { model, name, skeleton } in loads {
      let handle: ProxyHandle<StaticModelProxy> = self.model_handles.allocate();

      self.models.insert(
        name,
        ObjectModel::Posted {
          handle,
          sphere: model.sphere,
          skeleton: skeleton.filter(|_| model.skin.is_some()),
        },
      );
      updates.push(RenderSceneUpdate::AddModel { handle, model });
      self.is_unsettled = true;
    }
  }

  /// Settles the lighting of each hosted object whose estimate returned while it is still there.
  fn take_estimates(&mut self) {
    let ObjectOrigin::Host { estimates, .. } = &mut self.origin else {
      return;
    };

    for ObjectEstimate {
      key,
      transform,
      estimate,
    } in estimates.take()
    {
      let Ok(index) = self.wanted.binary_search_by_key(&key, |object| object.key) else {
        continue;
      };
      let object: &mut WantedObject = &mut self.wanted[index];

      // A movable object keeps the estimate asked where it stood: it would never settle while its transform updates.
      // todo: ask a movable object's lighting again once it has moved far from where its estimate was taken, written
      // into its standing place rather than standing it again.
      let is_where_asked: bool =
        object.place.transform == transform || object.place.mobility == StaticModelMobility::Movable;

      if object.lighting == ObjectLighting::Estimating && is_where_asked {
        object.place.lighting = estimate.map(|estimate| (estimate.cube.to_renderer_space().faces, estimate.sky));
        object.lighting = ObjectLighting::Settled;
        self.is_unsettled = true;
      }
    }
  }

  /// Places each wanted object whose model, lighting and group are ready, removes newly hidden ones, and requests
  /// lighting for hosted objects waiting only on it.
  fn settle(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation) {
    let Self {
      origin,
      wanted,
      models,
      spawn_lighting,
      object_handles,
      hidden_groups,
      hidden_objects,
      ..
    } = self;
    let filter: SpawnFilter<'_> = SpawnFilter {
      groups: *hidden_groups,
      objects: hidden_objects,
    };

    for object in wanted.iter_mut() {
      let is_shown: bool = filter.is_shown(object.place.group, object.place.object);

      if let Some(handle) = object.standing {
        if !is_shown {
          Self::take_out(object_handles, animation, updates, handle);
          object.standing = None;
        }

        continue;
      }

      let Some(ObjectModel::Posted {
        handle: model,
        sphere,
        skeleton,
      }) = models.get(&object.model).filter(|_| is_shown)
      else {
        continue;
      };

      if object.lighting == ObjectLighting::Unsettled {
        match origin {
          ObjectOrigin::Spawn(_) => {
            object.place.lighting = spawn_lighting.get(&object.place.object).map(|lit| (lit.cube, lit.sky));
            object.lighting = ObjectLighting::Settled;
          }
          ObjectOrigin::Host { estimates, .. } => {
            estimates.ask(EstimateAsk {
              key: object.key,
              transform: object.place.transform,
              sphere: *sphere,
            });
            object.lighting = ObjectLighting::Estimating;
          }
        }
      }

      if object.lighting != ObjectLighting::Settled {
        continue;
      }

      let handle: ProxyHandle<StaticObjectProxy> = object_handles.allocate();

      object.standing = Some(handle);
      updates.push(RenderSceneUpdate::AddObject {
        handle,
        model: *model,
        place: object.place,
      });

      if let Some(skeleton) = skeleton {
        animation.add(handle, skeleton, object.place.transform);
      }
    }
  }
}
