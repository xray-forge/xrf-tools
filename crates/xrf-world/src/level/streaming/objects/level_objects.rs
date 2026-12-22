use std::iter::Peekable;
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::vec::Drain;

use xrf_collections::HashSet;
use xrf_renderer_contract::{
  RenderLevelSpawn, RenderLoadFailure, RenderModelFailure, RenderObject, RenderSceneUpdate, StaticObjectTransform,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_streaming::{LoadPriority, LoadWorkers, LoaderReceiver};
use xrf_visual::AnimationMixer;

use crate::host::object::world_host_pose::WorldHostPose;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::animation::skinned_object::SkinnedObject;
use crate::level::effects::hosted_sockets::HostedSockets;
use crate::level::grass::hosted_grass::HostedGrass;
use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;
use crate::level::streaming::objects::lighting::lighting_blend::LightingBlend;
use crate::level::streaming::objects::lighting::object_estimates::ObjectEstimates;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::object_model::ObjectModel;
use crate::level::streaming::objects::models::object_models::ObjectModels;
use crate::level::streaming::objects::object_origin::ObjectOrigin;
use crate::level::streaming::objects::wanted_object::WantedObject;
use crate::level::streaming::objects::wanted_objects::WantedObjects;
use crate::level::streaming::spawn_filter::SpawnFilter;

/// Scene objects by key from one origin: the level's spawn, read once, or a host's provider, read each frame. Each
/// visual and pose is read once and posted as a model. An object is placed once its model is in, its lighting settled
/// and its group shown, and removed when unwanted or hidden. Every object but a first-person one gets estimated
/// lighting, a movable one's estimated again once it moves away and blended toward.
pub(crate) struct LevelObjects {
  source: Arc<dyn WorldLevelSource>,
  workers: LoadWorkers,
  origin: ObjectOrigin,
  wanted: WantedObjects,
  /// Buffer the next wanted list is merged into and swapped with, so merges stop allocating once grown.
  merged: WantedObjects,
  /// The models wanted objects stand as, and those kept a while longer.
  models: ObjectModels,
  estimates: ObjectEstimates,
  object_handles: ProxyAllocator<RenderObject>,
  /// Spawn groups hidden from the scene.
  hidden_groups: HiddenSpawnGroups,
  /// Individually hidden objects by pick name, ascending.
  hidden_objects: Vec<u32>,
  /// Whether a change may place or remove an object, so a pass over the wanted list is due.
  is_unsettled: bool,
  blend: LightingBlend,
  /// Whether a viewport shows its scene; a scene none shows reads nothing from its host, its objects standing as they
  /// were.
  is_shown: bool,
}

impl LevelObjects {
  /// Starts the objects of the level `source` reads, its spawn read from the first frame unless a host provides them
  /// before it.
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      origin: ObjectOrigin::Unread,
      models: ObjectModels::new(&source, workers),
      estimates: ObjectEstimates::start(&source, workers),
      workers: workers.clone(),
      wanted: WantedObjects::default(),
      merged: WantedObjects::default(),
      object_handles: ProxyAllocator::new(),
      hidden_groups: HiddenSpawnGroups::default(),
      hidden_objects: Vec::new(),
      is_unsettled: false,
      blend: LightingBlend::default(),
      is_shown: false,
      source,
    }
  }

  /// Reads the level's spawned objects on the workers, ahead of their other loads: every object's model waits for it.
  fn read_spawn(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> ObjectOrigin {
    let (sender, receiver) = LoaderReceiver::channel();
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);

    workers.after(
      &[&source.launch_inputs(workers, WorldLevelRead::Spawn)],
      move |workers| {
        workers.submit(LoadPriority::Critical, move || {
          let spawn: Option<RenderLevelSpawn> = reader
            .read_spawn()
            .inspect_err(|error| log::warn!("The level's spawned objects cannot be drawn: {error}"))
            .ok();

          let _ = sender.send(spawn);
        });
      },
    );

    ObjectOrigin::Spawn(Some(receiver))
  }

  /// Places what `provider` returns from the next frame instead of the current objects. Over the level's spawn every
  /// model is dropped and read again as the provider names it; over another provider its first frame is merged as any,
  /// so the objects it lists again keep their models and the rest go.
  pub(crate) fn set_provider(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    provider: Arc<dyn WorldObjectProvider>,
  ) {
    if matches!(self.origin, ObjectOrigin::Spawn(_)) {
      self.clear(updates, animation);
    }

    self.origin = ObjectOrigin::Host {
      provider,
      revision: None,
      frame: Box::default(),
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
    self.estimates = ObjectEstimates::start(&self.source, &self.workers);
    self.origin = match std::mem::replace(&mut self.origin, ObjectOrigin::Spawn(None)) {
      ObjectOrigin::Unread => ObjectOrigin::Unread,
      ObjectOrigin::Spawn(_) => Self::read_spawn(&self.source, &self.workers),
      ObjectOrigin::Host { provider, frame, .. } => ObjectOrigin::Host {
        provider,
        revision: None,
        frame,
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

    self.wanted.clear();
    self.blend.clear();
    self.estimates.clear();
    self.models.clear(updates, &self.source, &self.workers);
  }

  /// Returns whether the origin answered, every visual was read or failed, and every object's first lighting estimate
  /// is in; a movable object estimated again keeps it done. A host unread while no viewport shows the scene owes
  /// nothing but the models read ahead of it, so a level kept loaded stands ready on what it holds.
  pub(crate) fn is_done(&self) -> bool {
    let is_read: bool = match &self.origin {
      ObjectOrigin::Unread => false,
      ObjectOrigin::Spawn(reading) => reading.is_none(),
      ObjectOrigin::Host { revision, .. } => revision.is_some() || !self.is_shown,
    };

    is_read
      && self.models.is_done()
      && self
        .wanted
        .iter()
        .all(|object| !matches!(object.lighting, ObjectLighting::Estimating(_)))
  }

  /// Returns how many models were posted or failed, and how many were asked for so far.
  pub(crate) fn count_models(&self) -> (u32, u32) {
    self.models.count()
  }

  /// Returns the number of lighting estimates requested so far.
  #[cfg(test)]
  pub(crate) fn count_estimate_requests(&self) -> u32 {
    self.estimates.count_requested()
  }

  /// Returns the wanted object at `key`, if any.
  pub(crate) fn find_object(&self, key: WorldObjectKey) -> Option<&WantedObject> {
    self.wanted.find(key)
  }

  /// Lists unreadable visuals and refused models so far.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    self.models.list_failures()
  }

  /// Forgets each model the scene refused, with its objects, and records it as failed so no object uses it again.
  pub(crate) fn forget_failed_models(&mut self, animation: &mut LevelAnimation, failures: Vec<RenderModelFailure>) {
    for failure in failures {
      let Some(name) = self.models.refuse(failure) else {
        continue;
      };

      for object in self.wanted.iter_mut().filter(|object| object.model == name) {
        if let Some(handle) = object.standing.take() {
          Self::let_go(&mut self.object_handles, animation, handle);
        }
      }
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
    self.is_unsettled |= self.models.post(updates);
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

      if self.is_shown {
        let used: HashSet<&WorldObjectModel> = self.wanted.iter().map(|object| &object.model).collect();

        self.models.find_unused(&used, now);
      }
    }

    if self.is_shown {
      self.models.let_go_unused(updates, now);
    }

    self.attach_objects(animation);
  }

  /// Takes the spawn once read, or reads the provider's frame once, merging changed objects, then applies its movable
  /// transforms and cues its cycles. All transform updates post in one batch.
  fn read_origin(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation, now: Instant) {
    let mut updated: Vec<StaticObjectTransform> = Vec::new();

    match &mut self.origin {
      ObjectOrigin::Unread => self.origin = Self::read_spawn(&self.source, &self.workers),
      ObjectOrigin::Spawn(reading) => {
        if let Some(spawn) = LoaderReceiver::take_answer(reading, "spawn").flatten() {
          self.want_spawn(spawn);
        }
      }
      ObjectOrigin::Host { .. } if !self.is_shown => {}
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
        self.stand_poses(animation);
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

  /// Stands the bones this frame's provider gives on the animated objects standing; unknown keys and objects not
  /// standing are ignored.
  fn stand_poses(&mut self, animation: &mut LevelAnimation) {
    let Self { origin, wanted, .. } = self;
    let ObjectOrigin::Host { frame, .. } = origin else {
      return;
    };

    for WorldHostPose { key, bones } in frame.poses.drain(..) {
      if let Some(handle) = wanted.find_standing(key) {
        animation.stand(handle, bones);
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
      ObjectOrigin::Unread | ObjectOrigin::Spawn(_) => HostedGrass::default(),
    }
  }

  /// What the provider plays at its objects' sockets this frame; nothing from the level's spawn.
  pub(crate) fn list_sockets(&self) -> HostedSockets<'_> {
    match &self.origin {
      ObjectOrigin::Host { frame, .. } => HostedSockets {
        effects: &frame.effects,
        lights: &frame.lights,
      },
      ObjectOrigin::Unread | ObjectOrigin::Spawn(_) => HostedSockets::default(),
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
      origin,
      wanted,
      models,
      estimates,
      ..
    } = self;
    let ObjectOrigin::Host { frame, .. } = origin else {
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
    let names: Vec<WorldObjectModel> = Self::name_spawn_models(&spawn);

    self.models.set_detail(spawn.detail);

    for name in &names {
      self.models.ask(name);
    }

    self.wanted = spawn
      .objects
      .iter()
      .filter_map(|object| {
        let model: WorldObjectModel = names.get(object.visual as usize)?.clone();

        Some(WantedObject::from_spawn(object, model))
      })
      .collect::<Vec<WantedObject>>()
      .into();
    self.is_unsettled = true;
  }

  /// Reads `models` ahead of the host naming the objects that stand as them, at the detail the host's own read takes;
  /// one already read that no object stands as waits a whole [`ObjectModels::UNUSED_GRACE`] again.
  pub(crate) fn preload_models(&mut self, models: &[WorldObjectModel]) {
    self.is_unsettled |= self.models.preload(models);
  }

  /// The model of each of the spawn's visuals, in its order: a spawned object poses by its visual's own `idle`.
  fn name_spawn_models(spawn: &RenderLevelSpawn) -> Vec<WorldObjectModel> {
    spawn
      .visuals
      .iter()
      .map(|name| WorldObjectModel {
        visual: Arc::from(name.as_str()),
        pose: None,
        is_animated: false,
      })
      .collect()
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
      estimates,
      object_handles,
      is_unsettled,
      ..
    } = self;
    let ObjectOrigin::Host { frame, .. } = origin else {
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

          models.ask(&object.model);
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

  /// Says whether a viewport shows its scene, which alone reads its host's objects and lets go of unused models; one
  /// becoming shown settles again, finding the models read ahead that no object took.
  pub(crate) fn set_shown(&mut self, is_shown: bool) {
    self.is_unsettled |= is_shown && !self.is_shown;
    self.is_shown = is_shown;
  }

  /// Says whether the host covers the picture, which raises how many models a frame posts.
  pub(crate) fn set_covered(&mut self, is_covered: bool) {
    self.models.set_covered(is_covered);
  }

  /// Takes the lighting estimated since the last frame.
  fn take_estimates(&mut self) {
    self.is_unsettled |= self.blend.take(&mut self.wanted, self.estimates.take());
  }

  /// Places each wanted object whose model, lighting, group and parent are ready, removes newly hidden ones, and
  /// requests lighting for objects waiting only on it; a first-person object is lit by no estimate. Settles again next
  /// frame when an attached object still waits on its parent and this pass placed any object, which may be that parent.
  fn settle(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation) {
    let Self {
      wanted,
      models,
      estimates,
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
    let (mut is_any_orphaned, mut is_any_placed): (bool, bool) = (false, false);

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
      }) = models.find(&object.model).filter(|_| is_shown)
      else {
        continue;
      };

      if is_orphan {
        is_any_orphaned = true;

        continue;
      }

      if object.lighting == ObjectLighting::Unsettled {
        if object.is_first_person() {
          object.place.lighting = None;
          object.estimate = None;
          object.lighting = ObjectLighting::Settled;
        } else {
          object.lighting = ObjectLighting::Estimating(estimates.request(object, *sphere));
        }
      }

      if !object.lighting.is_settled() {
        continue;
      }

      let handle: ProxyHandle<RenderObject> = object_handles.allocate();

      object.standing = Some(handle);
      is_any_placed = true;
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

    *is_unsettled |= is_any_orphaned && is_any_placed;
  }
}
