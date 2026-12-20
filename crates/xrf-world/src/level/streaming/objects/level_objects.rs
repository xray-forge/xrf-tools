use std::iter::Peekable;
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::vec::Drain;

use xrf_collections::HashMap;
use xrf_renderer_contract::{
  LoadPriority, LoaderReceiver, RenderLevelSpawn, RenderLoadFailure, RenderModel, RenderModelFailure, RenderObject,
  RenderSceneUpdate, RenderSpawnLighting, RenderWorkers, StaticObjectTransform, take_answer,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::AnimationMixer;

use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::animation::skinned_object::SkinnedObject;
use crate::level::effects::hosted_sockets::HostedSockets;
use crate::level::grass::hosted_grass::HostedGrass;
use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;
use crate::level::streaming::objects::lighting::lighting_blend::LightingBlend;
use crate::level::streaming::objects::lighting::object_estimates::ObjectEstimates;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::model_load::ModelLoad;
use crate::level::streaming::objects::models::model_name::ModelName;
use crate::level::streaming::objects::models::model_reader::ModelReader;
use crate::level::streaming::objects::models::object_model::ObjectModel;
use crate::level::streaming::objects::object_origin::ObjectOrigin;
use crate::level::streaming::objects::wanted_object::WantedObject;
use crate::level::streaming::objects::wanted_objects::WantedObjects;
use crate::level::streaming::spawn_filter::SpawnFilter;

/// Scene objects by key from one origin: the level's spawn, read once, or a host's provider, read each frame. Each
/// visual and pose is read once and posted as a model. An object is placed once its model is in, its lighting settled
/// and its group shown, and removed when unwanted or hidden. Hosted objects get estimated lighting, a movable one's
/// estimated again once it moves away and blended toward; spawned ones use the level source's.
pub(crate) struct LevelObjects {
  source: Arc<dyn WorldLevelSource>,
  workers: RenderWorkers,
  origin: ObjectOrigin,
  wanted: WantedObjects,
  /// Buffer the next wanted list is merged into and swapped with, so merges stop allocating once grown.
  merged: WantedObjects,
  /// Every model wanted so far, by visual and pose.
  // todo: let a model go once no wanted object stands as it; it stays posted until the scene clears, so a provider
  // whose objects come and go only grows it.
  models: HashMap<ModelName, ObjectModel>,
  reader: ModelReader,
  /// Level source lighting of its spawned objects by index, from model batches.
  spawn_lighting: HashMap<u32, RenderSpawnLighting>,
  model_handles: ProxyAllocator<RenderModel>,
  object_handles: ProxyAllocator<RenderObject>,
  /// Spawn groups hidden from the scene.
  hidden_groups: HiddenSpawnGroups,
  /// Individually hidden objects by pick name, ascending.
  hidden_objects: Vec<u32>,
  /// Models the scene refused, which no object uses.
  failed_models: Vec<RenderLoadFailure>,
  /// Whether a change may place or remove an object, so a pass over the wanted list is due.
  is_unsettled: bool,
  blend: LightingBlend,
  /// Whether the host covers the picture (`LevelStreaming::set_covered`).
  is_covered: bool,
}

impl LevelObjects {
  /// Most models posted a frame, and most while the host covers the picture, when the scene's cost of taking them in
  /// shows nowhere.
  const MODELS_PER_FRAME: usize = 16;
  const COVERED_MODELS_PER_FRAME: usize = 128;

  /// Starts reading the level's spawn from `source` on the workers.
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    Self {
      origin: Self::read_spawn(&source, workers),
      reader: ModelReader::new(Arc::clone(&source), workers),
      workers: workers.clone(),
      wanted: WantedObjects::default(),
      merged: WantedObjects::default(),
      models: HashMap::new(),
      spawn_lighting: HashMap::new(),
      model_handles: ProxyAllocator::new(),
      object_handles: ProxyAllocator::new(),
      hidden_groups: HiddenSpawnGroups::default(),
      hidden_objects: Vec::new(),
      failed_models: Vec::new(),
      is_unsettled: false,
      blend: LightingBlend::default(),
      is_covered: false,
      source,
    }
  }

  /// Reads the level's spawned objects on the workers, ahead of their other loads: every object's model waits for it.
  fn read_spawn(source: &Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> ObjectOrigin {
    let (sender, receiver) = LoaderReceiver::channel();
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);

    workers.submit(LoadPriority::Critical, move || {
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
      frame: Box::default(),
      estimates: Box::new(ObjectEstimates::start(&self.source, &self.workers)),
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
      ObjectOrigin::Host { provider, frame, .. } => ObjectOrigin::Host {
        provider,
        revision: None,
        frame,
        estimates: Box::new(ObjectEstimates::start(&self.source, &self.workers)),
      },
    };
  }

  /// Removes every model and its objects from the scene, and forgets what was wanted and read.
  fn clear(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation) {
    for object in self.wanted.iter_mut() {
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
    self.blend.clear();
    self.models.clear();
    self.spawn_lighting.clear();
    self.failed_models.clear();
    self.reader = ModelReader::new(Arc::clone(&self.source), &self.workers);
  }

  /// Returns whether the origin answered, every visual was read or failed, and every hosted object's first lighting
  /// estimate is in; a movable object estimated again keeps it done.
  pub(crate) fn is_done(&self) -> bool {
    let is_read: bool = match &self.origin {
      ObjectOrigin::Spawn(reading) => reading.is_none(),
      ObjectOrigin::Host { revision, .. } => revision.is_some(),
    };

    is_read
      && self.reader.is_done()
      && self
        .wanted
        .iter()
        .all(|object| object.lighting != ObjectLighting::Estimating)
  }

  /// Returns how many models were posted or failed, and how many were asked for so far.
  pub(crate) fn count_models(&self) -> (u32, u32) {
    (self.reader.count_read(), self.reader.get_total())
  }

  /// Returns the number of lighting estimates requested of the provider's objects so far.
  #[cfg(test)]
  pub(crate) fn count_estimate_requests(&self) -> usize {
    match &self.origin {
      ObjectOrigin::Host { estimates, .. } => estimates.count_requested(),
      ObjectOrigin::Spawn(_) => 0,
    }
  }

  /// Returns the wanted object at `key`, if any.
  pub(crate) fn find_object(&self, key: WorldObjectKey) -> Option<&WantedObject> {
    self.wanted.find(key)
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

  /// Posts this frame's changes, `step` after the last: the origin's current wants, a few finished models, estimated
  /// lighting and the blend toward it, and objects placed or removed per these and `hidden`.
  pub(crate) fn stream(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    now: Instant,
    step: Duration,
    hidden: SpawnFilter<'_>,
  ) {
    self.read_origin(updates, animation, now);
    self.take_models(updates);
    self.take_estimates();
    self.blend.advance(updates, &mut self.wanted, step);

    if self.hidden_groups != hidden.groups || self.hidden_objects != hidden.objects {
      self.hidden_groups = hidden.groups;
      self.hidden_objects.clear();
      self.hidden_objects.extend_from_slice(hidden.objects);
      self.is_unsettled = true;
    }

    if std::mem::take(&mut self.is_unsettled) {
      self.settle(updates, animation);
    }

    self.attach_objects(animation);
  }

  /// Takes the spawn once read, or reads the provider's frame once, merging changed objects, then applies its movable
  /// transforms and cues its cycles. All transform updates post in one batch.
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
        frame,
        ..
      } => {
        frame.clear();

        if let WorldObjectRead::Changed { revision: changed } = provider.read(now, *revision, frame) {
          *revision = Some(changed);
          self.merge(updates, animation, &mut updated);
        }

        self.apply_transforms(&mut updated);
        self.cue_cycles(animation);
      }
    }

    if !updated.is_empty() {
      for moved in &updated {
        animation.place(moved.handle, moved.transform);
      }

      updates.push(RenderSceneUpdate::UpdateTransforms(updated));
    }
  }

  /// Cues this frame's provider cycles on the animated objects standing; unknown keys and objects not standing are
  /// ignored.
  fn cue_cycles(&mut self, animation: &mut LevelAnimation) {
    let Self { origin, wanted, .. } = self;
    let ObjectOrigin::Host { frame, .. } = origin else {
      return;
    };

    for cycle in frame.cycles.drain(..) {
      if let Some(handle) = wanted.find_standing(cycle.key) {
        animation.cue(handle, cycle);
      }
    }
  }

  /// What bends the grass this frame; nothing from the level's spawn.
  pub(crate) fn list_grass(&self) -> HostedGrass<'_> {
    match &self.origin {
      ObjectOrigin::Host { frame, .. } => HostedGrass {
        benders: &frame.grass_benders,
        shots: &frame.grass_shots,
      },
      ObjectOrigin::Spawn(_) => HostedGrass::default(),
    }
  }

  /// What the provider plays at its objects' sockets this frame; nothing from the level's spawn.
  pub(crate) fn list_sockets(&self) -> HostedSockets<'_> {
    match &self.origin {
      ObjectOrigin::Host { frame, .. } => HostedSockets {
        effects: &frame.effects,
        lights: &frame.lights,
      },
      ObjectOrigin::Spawn(_) => HostedSockets::default(),
    }
  }

  /// Hangs each standing attached object from its parent's bone, at its offset this frame.
  fn attach_objects(&self, animation: &mut LevelAnimation) {
    for object in self.wanted.iter() {
      let (Some(handle), Some(attachment)) = (object.standing, object.attachment.as_ref()) else {
        continue;
      };

      if let Some(parent) = self.wanted.find_standing(attachment.parent) {
        animation.attach(handle, parent, attachment, object.place.transform);
      }
    }
  }

  /// Applies this frame's provider transforms to movable objects, placed or not, and requests the lighting of those far
  /// from where it was estimated; static objects and unknown keys are ignored.
  fn apply_transforms(&mut self, updated: &mut Vec<StaticObjectTransform>) {
    let Self {
      origin, wanted, models, ..
    } = self;
    let ObjectOrigin::Host { frame, estimates, .. } = origin else {
      return;
    };

    for moved in frame.transforms.drain(..) {
      if let Some(object) = wanted.find_mut(moved.key)
        && object.follow(moved, updated)
      {
        estimates.relight(object, models);
      }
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
        is_animated: false,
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
      .filter_map(|object| {
        let model: ModelName = names.get(object.visual as usize)?.clone();

        Some(WantedObject::from_spawn(object, model))
      })
      .collect::<Vec<WantedObject>>()
      .into();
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
    let ObjectOrigin::Host { frame, estimates, .. } = origin else {
      return;
    };
    let mut release = |object: WantedObject, is_unsettled: &mut bool| {
      if let Some(handle) = object.standing {
        Self::take_out(object_handles, animation, updates, handle);
      }

      *is_unsettled = true;
    };
    let mut before: Peekable<Drain<'_, WantedObject>> = wanted.drain().peekable();

    merged.clear();

    for hosted in frame.objects.drain(..) {
      while let Some(gone) = before.next_if(|object| object.key < hosted.key) {
        release(gone, is_unsettled);
      }

      match before.next_if(|object| object.key == hosted.key) {
        Some(same) if same.is_unchanged(&hosted) => merged.push(same),
        Some(mut same) if same.is_only_moved(&hosted) => {
          let moved: WorldHostTransform = WorldHostTransform {
            key: hosted.key,
            transform: hosted.transform,
            is_teleport: false,
          };

          if same.follow(moved, updated) {
            estimates.relight(&mut same, models);
          }

          merged.push(same);
        }
        same => {
          if let Some(same) = same {
            release(same, is_unsettled);
          }

          let object: WantedObject = WantedObject::from_host(hosted);

          if !models.contains_key(&object.model) {
            models.insert(object.model.clone(), ObjectModel::Reading);
            reader.ask(object.model.clone());
          }

          *is_unsettled = true;
          merged.push(object);
        }
      }
    }

    for gone in before {
      release(gone, is_unsettled);
    }

    std::mem::swap(wanted, merged);
  }

  /// Drops a placed object's handle and stops posing it when the scene removes it implicitly, with its model or never
  /// having taken it.
  fn let_go(
    handles: &mut ProxyAllocator<RenderObject>,
    animation: &mut LevelAnimation,
    handle: ProxyHandle<RenderObject>,
  ) {
    animation.remove(handle);
    handles.free(handle);
  }

  /// Drops a placed object and tells the scene to remove it.
  fn take_out(
    handles: &mut ProxyAllocator<RenderObject>,
    animation: &mut LevelAnimation,
    updates: &mut Vec<RenderSceneUpdate>,
    handle: ProxyHandle<RenderObject>,
  ) {
    Self::let_go(handles, animation, handle);
    updates.push(RenderSceneUpdate::RemoveObject(handle));
  }

  /// Says whether the host covers the picture, which raises how many models a frame posts.
  pub(crate) fn set_covered(&mut self, is_covered: bool) {
    self.is_covered = is_covered;
  }

  /// Posts a few finished models per frame, keeping the lighting their batches carry for spawn objects.
  fn take_models(&mut self, updates: &mut Vec<RenderSceneUpdate>) {
    let mut lighting: Vec<RenderSpawnLighting> = Vec::new();
    let limit: usize = match self.is_covered {
      true => Self::COVERED_MODELS_PER_FRAME,
      false => Self::MODELS_PER_FRAME,
    };
    let loads: Vec<ModelLoad> = self.reader.take(limit, &mut lighting);

    self
      .spawn_lighting
      .extend(lighting.into_iter().map(|lit| (lit.object, lit)));

    for ModelLoad { model, name, skeleton } in loads {
      let handle: ProxyHandle<RenderModel> = self.model_handles.allocate();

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

  /// Takes the lighting estimated of the provider's objects since the last frame.
  fn take_estimates(&mut self) {
    if let ObjectOrigin::Host { estimates, .. } = &mut self.origin {
      self.is_unsettled |= self.blend.take(&mut self.wanted, estimates.take());
    }
  }

  /// Places each wanted object whose model, lighting, group and parent are ready, removes newly hidden ones, and
  /// requests lighting for hosted objects waiting only on it; a first-person object is lit by no estimate. Settles
  /// again next frame when an attached object waited on a parent placed after it.
  fn settle(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation) {
    let Self {
      origin,
      wanted,
      models,
      spawn_lighting,
      object_handles,
      hidden_groups,
      hidden_objects,
      is_unsettled,
      ..
    } = self;
    let filter: SpawnFilter<'_> = SpawnFilter {
      groups: *hidden_groups,
      objects: hidden_objects,
    };

    for index in 0..wanted.count() {
      let is_orphan: bool = wanted.is_orphan(index);
      let Some(object) = wanted.get_mut(index) else {
        continue;
      };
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

      if is_orphan {
        *is_unsettled = true;

        continue;
      }

      if object.lighting == ObjectLighting::Unsettled {
        match origin {
          _ if object.is_first_person() => {
            object.place.lighting = None;
            object.estimate = None;
            object.lighting = ObjectLighting::Settled;
          }
          ObjectOrigin::Spawn(_) => {
            object.place.lighting = spawn_lighting.get(&object.place.object).map(|lit| lit.hemisphere);
            object.estimate = object.place.lighting;
            object.lighting = ObjectLighting::Settled;
          }
          ObjectOrigin::Host { estimates, .. } => {
            estimates.request(object, *sphere);
            object.lighting = ObjectLighting::Estimating;
          }
        }
      }

      if !object.lighting.is_settled() {
        continue;
      }

      let handle: ProxyHandle<RenderObject> = object_handles.allocate();

      object.standing = Some(handle);
      updates.push(RenderSceneUpdate::AddObject {
        handle,
        model: *model,
        place: object.place,
      });

      if let Some(skeleton) = skeleton {
        let mixer: Option<AnimationMixer> = object.model.is_animated.then(AnimationMixer::default);

        animation.add(
          handle,
          SkinnedObject::new(skeleton, &object.model.visual, object.place.transform)
            .with_mixer(mixer)
            .with_bone_visibility(object.bone_visibility.clone()),
        );
      }
    }
  }
}
