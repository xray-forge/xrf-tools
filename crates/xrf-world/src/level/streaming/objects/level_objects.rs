use std::collections::HashMap;
use std::iter::Peekable;
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::vec::Drain;

use xrf_math::glam::{Mat4, Vec4};
use xrf_renderer::{
  LoaderReceiver, RenderLevelSpawn, RenderLoadFailure, RenderModelFailure, RenderSceneUpdate, RenderSpawnLighting,
  RenderSpawnObject, RenderWorkers, StaticModelMobility, StaticModelPlace, StaticModelProxy, StaticObjectLighting,
  StaticObjectProxy, StaticObjectTransform, take_answer,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::AnimationMixer;

use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::animation::skinned_object::SkinnedObject;
use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;
use crate::level::streaming::objects::lighting::estimate_request::EstimateRequest;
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
/// and its group shown, and removed when unwanted or hidden. Hosted objects get estimated lighting, a movable one's
/// estimated again once it moves away and blended toward; spawned ones use the level source's.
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
  /// Objects whose drawn lighting differs from their latest estimate, each once.
  blending: Vec<WorldObjectKey>,
}

impl LevelObjects {
  /// Maximum models posted per frame.
  const MODELS_PER_FRAME: usize = 16;

  /// How far a movable object moves from where its lighting was estimated before it is estimated again, in metres.
  const RELIGHT_DISTANCE: f32 = 1.0;

  /// The share of the way to its latest estimate an object's drawn lighting moves a second; xray16:
  /// `ps_r2_lt_smooth`.
  const LIGHTING_SMOOTHING: f32 = 1.0;

  /// How near every term of the drawn lighting comes to the estimate before it lands on it: half a step of the byte a
  /// face is packed into, and of an 8-bit display, so nothing seen changes.
  const LIGHTING_EPSILON: f32 = 0.5 / 255.0;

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
      blending: Vec::new(),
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
      cycles: Vec::new(),
      effects: Vec::new(),
      lights: Vec::new(),
      grass_benders: Vec::new(),
      grass_shots: Vec::new(),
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
      ObjectOrigin::Host {
        provider,
        read,
        transforms,
        cycles,
        effects,
        lights,
        grass_benders,
        grass_shots,
        ..
      } => ObjectOrigin::Host {
        provider,
        revision: None,
        read,
        transforms,
        cycles,
        effects,
        lights,
        grass_benders,
        grass_shots,
        estimates: Box::new(ObjectEstimates::start(&self.source, &self.workers)),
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
    self.blending.clear();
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

  /// Returns the number of lighting estimates requested of the provider's objects so far.
  #[cfg(test)]
  pub(crate) fn count_estimate_requests(&self) -> usize {
    match &self.origin {
      ObjectOrigin::Host { estimates, .. } => estimates.count_requested(),
      ObjectOrigin::Spawn(_) => 0,
    }
  }

  /// Returns the wanted object at `key`, if any.
  #[cfg(test)]
  pub(crate) fn find_object(&self, key: WorldObjectKey) -> Option<&WantedObject> {
    self
      .wanted
      .binary_search_by_key(&key, |object| object.key)
      .ok()
      .map(|index| &self.wanted[index])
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
    self.blend_lighting(updates, step);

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
        self.read_cycles(now, animation);
        self.read_sockets(now);
        self.read_grass(now);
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
  fn read_cycles(&mut self, now: Instant, animation: &mut LevelAnimation) {
    let Self { origin, wanted, .. } = self;
    let ObjectOrigin::Host { provider, cycles, .. } = origin else {
      return;
    };

    cycles.clear();
    provider.read_cycles(now, cycles);

    for cycle in cycles.drain(..) {
      if let Some(handle) = Self::find_standing(wanted, cycle.key) {
        animation.cue(handle, cycle);
      }
    }
  }

  /// Takes the effects the provider started since the last frame and reads the lights it stands this frame.
  fn read_sockets(&mut self, now: Instant) {
    let ObjectOrigin::Host {
      provider,
      effects,
      lights,
      ..
    } = &mut self.origin
    else {
      return;
    };

    effects.clear();
    provider.take_effects(effects);
    lights.clear();
    provider.read_lights(now, lights);
  }

  /// Reads the creatures the provider bends the grass by this frame and takes the shots it fired since the last.
  fn read_grass(&mut self, now: Instant) {
    let ObjectOrigin::Host {
      provider,
      grass_benders,
      grass_shots,
      ..
    } = &mut self.origin
    else {
      return;
    };

    grass_benders.clear();
    provider.read_grass_benders(now, grass_benders);
    grass_shots.clear();
    provider.take_grass_shots(grass_shots);
  }

  /// The creatures bending the grass this frame and the shots fired; none from the level's spawn.
  pub(crate) fn list_grass(&self) -> (&[WorldHostGrassBender], &[WorldHostGrassShot]) {
    match &self.origin {
      ObjectOrigin::Host {
        grass_benders,
        grass_shots,
        ..
      } => (grass_benders, grass_shots),
      ObjectOrigin::Spawn(_) => (&[], &[]),
    }
  }

  /// The effects the provider started this frame and the lights it stands; none from the level's spawn.
  pub(crate) fn list_sockets(&self) -> (&[WorldHostEffect], &[WorldHostLight]) {
    match &self.origin {
      ObjectOrigin::Host { effects, lights, .. } => (effects, lights),
      ObjectOrigin::Spawn(_) => (&[], &[]),
    }
  }

  /// The scene handle of the object at `key` while it stands, and whether it stands in first person.
  pub(crate) fn find_socket_object(&self, key: WorldObjectKey) -> Option<(ProxyHandle<StaticObjectProxy>, bool)> {
    let object: &WantedObject = &self.wanted[self.wanted.binary_search_by_key(&key, |object| object.key).ok()?];

    Some((
      object.standing?,
      object.place.mobility == StaticModelMobility::FirstPerson,
    ))
  }

  /// Hangs each standing attached object from its parent's bone, at its offset this frame.
  fn attach_objects(&self, animation: &mut LevelAnimation) {
    for object in &self.wanted {
      let (Some(handle), Some(attachment)) = (object.standing, object.attachment.as_ref()) else {
        continue;
      };

      if let Some(parent) = Self::find_standing(&self.wanted, attachment.parent) {
        animation.attach(handle, parent, (attachment, object.place.transform));
      }
    }
  }

  /// The scene handle of the wanted object at `key` while it stands.
  fn find_standing(wanted: &[WantedObject], key: WorldObjectKey) -> Option<ProxyHandle<StaticObjectProxy>> {
    wanted
      .binary_search_by_key(&key, |object| object.key)
      .ok()
      .and_then(|index| wanted[index].standing)
  }

  /// Applies this frame's provider transforms to movable objects, placed or not, and requests the lighting of those far
  /// from where it was estimated; static objects and unknown keys are ignored.
  fn read_transforms(&mut self, now: Instant, updated: &mut Vec<StaticObjectTransform>) {
    let Self {
      origin, wanted, models, ..
    } = self;
    let ObjectOrigin::Host {
      provider,
      transforms,
      estimates,
      ..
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

      if Self::update_transform(&mut wanted[index], transform, is_teleport, updated) {
        Self::relight(&mut wanted[index], models, estimates);
      }
    }
  }

  /// Sets a moving object's transform, posting the update when placed, and returns whether it moved; static objects
  /// are ignored. An attached object's transform is from its parent's bone, which the animation places it by.
  fn update_transform(
    object: &mut WantedObject,
    transform: Mat4,
    is_teleport: bool,
    updated: &mut Vec<StaticObjectTransform>,
  ) -> bool {
    if !object.place.mobility.is_moving() || object.place.transform == transform {
      return false;
    }

    object.place.transform = transform;

    if let Some(handle) = object.standing.filter(|_| object.attachment.is_none()) {
      updated.push(StaticObjectTransform {
        handle,
        transform,
        is_teleport,
      });
    }

    true
  }

  /// Requests a settled object's lighting again once it stands `RELIGHT_DISTANCE` or more from where it was last
  /// estimated, one request at a time; its drawn lighting stays until the answer. A first-person object takes none.
  fn relight(object: &mut WantedObject, models: &HashMap<ModelName, ObjectModel>, estimates: &mut ObjectEstimates) {
    let distance: f32 = object.place.transform.w_axis.truncate().distance(object.estimated_at);
    let is_estimated: bool = object.place.mobility != StaticModelMobility::FirstPerson;

    if !is_estimated || object.lighting != ObjectLighting::Settled || distance < Self::RELIGHT_DISTANCE {
      return;
    }

    if let Some(ObjectModel::Posted { sphere, .. }) = models.get(&object.model) {
      Self::request_estimate(object, *sphere, estimates);
      object.lighting = ObjectLighting::Updating;
    }
  }

  /// Requests an object's lighting where it stands now, with its model's `sphere`.
  fn request_estimate(object: &mut WantedObject, sphere: Vec4, estimates: &mut ObjectEstimates) {
    estimates.request(EstimateRequest {
      key: object.key,
      transform: object.place.transform,
      sphere,
    });
    object.estimated_at = object.place.transform.w_axis.truncate();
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
      .filter_map(|object: &RenderSpawnObject| {
        let transform: Mat4 = Mat4::from_cols_array(&object.transform);

        Some(WantedObject {
          key: WorldObjectKey::new(u64::from(object.index)),
          model: names.get(object.visual as usize)?.clone(),
          place: StaticModelPlace {
            object: object.index,
            transform,
            lighting: None,
            group: object.group.get_index(),
            mobility: StaticModelMobility::Static,
          },
          lighting: ObjectLighting::Unsettled,
          estimate: None,
          estimated_at: transform.w_axis.truncate(),
          standing: None,
          attachment: None,
          bone_visibility: Vec::new(),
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
    let ObjectOrigin::Host { read, estimates, .. } = origin else {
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
          if Self::update_transform(&mut same, hosted.transform, false, updated) {
            Self::relight(&mut same, models, estimates);
          }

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
            is_animated: hosted.is_animated,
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
            estimate: None,
            estimated_at: hosted.transform.w_axis.truncate(),
            standing: None,
            attachment: hosted.attachment,
            bone_visibility: hosted.bone_visibility,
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

  /// Returns whether a moving wanted object differs from the provider only in transform, which takes a transform
  /// update.
  fn is_transform_changed(object: &WantedObject, hosted: &WorldHostObject) -> bool {
    object.place.mobility.is_moving() && Self::is_same_but_place(object, hosted)
  }

  /// Returns whether a wanted object matches the provider's visual, pose, pick, group, mobility, attachment and bones
  /// shown.
  fn is_same_but_place(object: &WantedObject, hosted: &WorldHostObject) -> bool {
    (Arc::ptr_eq(&object.model.visual, &hosted.visual) || object.model.visual == hosted.visual)
      && object.model.pose == hosted.pose
      && object.model.is_animated == hosted.is_animated
      && object.place.object == hosted.pick
      && object.place.group == Self::get_group_index(hosted)
      && object.place.mobility == StaticModelMobility::from(hosted.mobility)
      && object.attachment == hosted.attachment
      && object.bone_visibility == hosted.bone_visibility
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

  /// Settles the lighting of each hosted object whose estimate returned while it is still there: a first estimate is
  /// drawn whole, a later one blended toward.
  fn take_estimates(&mut self) {
    let Self {
      origin,
      wanted,
      blending,
      is_unsettled,
      ..
    } = self;
    let ObjectOrigin::Host { estimates, .. } = origin else {
      return;
    };

    for ObjectEstimate {
      key,
      transform,
      estimate,
    } in estimates.take()
    {
      let Ok(index) = wanted.binary_search_by_key(&key, |object| object.key) else {
        continue;
      };
      let object: &mut WantedObject = &mut wanted[index];
      let lighting: Option<([f32; 6], f32)> =
        estimate.map(|estimate| (estimate.cube.to_renderer_space().faces, estimate.sky));

      match object.lighting {
        // A movable object takes the estimate wherever it stands by now: it would never settle while it moves.
        ObjectLighting::Estimating if object.place.transform == transform || object.place.mobility.is_moving() => {
          object.place.lighting = lighting;
          object.estimate = lighting;
          object.lighting = ObjectLighting::Settled;
          *is_unsettled = true;
        }
        ObjectLighting::Updating => {
          let is_blending: bool = object.place.lighting != object.estimate;

          object.estimate = lighting;
          object.lighting = ObjectLighting::Settled;

          if !is_blending && object.place.lighting != lighting {
            blending.push(key);
          }
        }
        _ => {}
      }
    }
  }

  /// Moves each blending object's drawn lighting toward its latest estimate by `step` of X-Ray's smoothing, posting
  /// those standing in one batch; lighting either side of which is unknown is drawn whole.
  fn blend_lighting(&mut self, updates: &mut Vec<RenderSceneUpdate>, step: Duration) {
    if self.blending.is_empty() {
      return;
    }

    let Self { wanted, blending, .. } = self;
    // xray16: `CROS_impl::update_smooth`.
    let share: f32 = (step.as_secs_f32() * Self::LIGHTING_SMOOTHING).clamp(0.0, 1.0);
    let mut lit: Vec<StaticObjectLighting> = Vec::with_capacity(blending.len());

    blending.retain(|key| {
      let Ok(index) = wanted.binary_search_by_key(key, |object| object.key) else {
        return false;
      };
      let object: &mut WantedObject = &mut wanted[index];
      let blended: Option<([f32; 6], f32)> = match (object.place.lighting, object.estimate) {
        (Some(drawn), Some(estimate)) => Some(Self::blend(drawn, estimate, share)),
        (_, estimate) => estimate,
      };

      if blended != object.place.lighting {
        object.place.lighting = blended;

        if let Some(handle) = object.standing {
          lit.push(StaticObjectLighting {
            handle,
            lighting: blended,
          });
        }
      }

      blended != object.estimate
    });

    if !lit.is_empty() {
      updates.push(RenderSceneUpdate::UpdateLighting(lit));
    }
  }

  /// Moves `drawn` lighting `share` of the way to `estimate`, landing on it once every term is within
  /// `LIGHTING_EPSILON`.
  fn blend(
    (faces, sky): ([f32; 6], f32),
    (estimate_faces, estimate_sky): ([f32; 6], f32),
    share: f32,
  ) -> ([f32; 6], f32) {
    let faces: [f32; 6] = std::array::from_fn(|face| faces[face] + (estimate_faces[face] - faces[face]) * share);
    let sky: f32 = sky + (estimate_sky - sky) * share;
    let is_near: bool = (sky - estimate_sky).abs() < Self::LIGHTING_EPSILON
      && faces
        .iter()
        .zip(&estimate_faces)
        .all(|(face, estimate)| (face - estimate).abs() < Self::LIGHTING_EPSILON);

    if is_near {
      (estimate_faces, estimate_sky)
    } else {
      (faces, sky)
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

    for index in 0..wanted.len() {
      let is_orphan: bool = wanted[index]
        .attachment
        .as_ref()
        .is_some_and(|attachment| Self::find_standing(wanted, attachment.parent).is_none());
      let object: &mut WantedObject = &mut wanted[index];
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
          _ if object.place.mobility == StaticModelMobility::FirstPerson => {
            object.place.lighting = None;
            object.estimate = None;
            object.lighting = ObjectLighting::Settled;
          }
          ObjectOrigin::Spawn(_) => {
            object.place.lighting = spawn_lighting.get(&object.place.object).map(|lit| (lit.cube, lit.sky));
            object.estimate = object.place.lighting;
            object.lighting = ObjectLighting::Settled;
          }
          ObjectOrigin::Host { estimates, .. } => {
            Self::request_estimate(object, *sphere, estimates);
            object.lighting = ObjectLighting::Estimating;
          }
        }
      }

      if !object.lighting.is_settled() {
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
        let mixer: Option<AnimationMixer> = object.model.is_animated.then(AnimationMixer::default);

        animation.add(
          handle,
          SkinnedObject::new(skeleton, (&object.model.visual, object.place.transform), mixer)
            .with_bone_visibility(object.bone_visibility.clone()),
        );
      }
    }
  }
}
