use std::iter::Peekable;
use std::sync::Arc;
use std::vec::Drain;

use xrf_collections::HashSet;
use xrf_renderer_contract::{
  RenderLoadFailure, RenderModel, RenderModelFailure, RenderObject, RenderPlacedLight, RenderSceneUpdate,
  StaticObjectHemisphere, StaticObjectLighting, StaticObjectTransform,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_streaming::{LoadPriority, LoadWorkers, LoaderReceiver};
use xrf_visual::AnimationMixer;

use crate::host::object::world_host_pose::WorldHostPose;
use crate::host::object::world_host_sustained_sound::WorldHostSustainedSound;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::host::spawn::world_level_spawn::WorldLevelSpawn;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::attachment_bone::AttachmentBone;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::animation::skinned_object::SkinnedObject;
use crate::level::effects::anchor_places::AnchorPlaces;
use crate::level::effects::hosted_effects::HostedEffects;
use crate::level::grass::hosted_grass::HostedGrass;
use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;
use crate::level::streaming::objects::launch_offsets::LaunchOffsets;
use crate::level::streaming::objects::lighting::lighting_blend::LightingBlend;
use crate::level::streaming::objects::lighting::object_estimates::ObjectEstimates;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::lights::object_lights::ObjectLights;
use crate::level::streaming::objects::models::object_model::ObjectModel;
use crate::level::streaming::objects::models::object_models::ObjectModels;
use crate::level::streaming::objects::object_origin::ObjectOrigin;
use crate::level::streaming::objects::wanted_object::WantedObject;
use crate::level::streaming::objects::wanted_objects::WantedObjects;
use crate::level::streaming::spawn_filter::SpawnFilter;
use crate::level::streaming::streaming_context::StreamingContext;

/// Scene objects by key from one origin: the level's spawn, read once, or a host's provider, read each frame.
///
/// Each visual and pose is read once and posted as a model. An object is placed once its model is posted, its lighting
/// is settled and its group is shown, and removed when unwanted or hidden. In play it also waits for its model's
/// textures and the skeleton that poses it, so it never shows blank or unposed; a level that opens or is covered waits
/// for them itself. All but first-person objects get estimated lighting; a movable one is estimated again after moving
/// away and blends to the result. An attached object is placed once its parent stands and has the bone, and takes the
/// parent's lighting. The light a hosted object gives stands beside it ([`ObjectLights`]).
pub(crate) struct LevelObjects {
  source: Arc<dyn WorldLevelSource>,
  workers: LoadWorkers,
  origin: ObjectOrigin,
  wanted: WantedObjects,
  /// Buffer the next wanted list is merged into, then swapped, so merges stop allocating once it has grown.
  merged: WantedObjects,
  /// Models of the wanted objects, and unused ones kept for a while.
  models: ObjectModels,
  estimates: ObjectEstimates,
  /// Models the host keeps loaded with no object using them.
  resident_models: Vec<WorldObjectModel>,
  /// Lights that the host's objects give.
  lights: ObjectLights,
  /// Ways of the objects drawn as leaving a socket.
  launch_offsets: LaunchOffsets,
  object_handles: ProxyAllocator<RenderObject>,
  /// Spawn groups hidden from the scene.
  hidden_groups: HiddenSpawnGroups,
  /// Individually hidden objects by pick name, ascending.
  hidden_objects: Vec<u32>,
  /// Whether a change may place or remove an object, so the wanted list needs a pass.
  is_unsettled: bool,
  /// Whether an object waits only for its model's textures or skeleton.
  is_awaiting_models: bool,
  /// Whether everything the level opens with has been resident once.
  is_opened: bool,
  blend: LightingBlend,
  /// Whether a viewport shows the scene; otherwise the host is not read and its objects stay as they were.
  is_shown: bool,
}

impl LevelObjects {
  /// Creates the objects of the level `source`; the spawn is read from the first frame unless a host provides objects
  /// first.
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      origin: ObjectOrigin::Unread,
      models: ObjectModels::new(&source, workers),
      estimates: ObjectEstimates::start(&source, workers),
      lights: ObjectLights::new(&source, workers),
      launch_offsets: LaunchOffsets::default(),
      workers: workers.clone(),
      wanted: WantedObjects::default(),
      merged: WantedObjects::default(),
      resident_models: Vec::new(),
      object_handles: ProxyAllocator::new(),
      hidden_groups: HiddenSpawnGroups::default(),
      hidden_objects: Vec::new(),
      is_unsettled: false,
      is_awaiting_models: false,
      is_opened: false,
      blend: LightingBlend::default(),
      is_shown: false,
      source,
    }
  }

  /// Reads the spawn on the workers before their other loads, since every object's model waits for it.
  fn read_spawn(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> ObjectOrigin {
    let (sender, receiver) = LoaderReceiver::channel();
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);

    workers.after(
      &[&source.launch_inputs(workers, WorldLevelRead::Spawn)],
      move |workers| {
        workers.submit(LoadPriority::Critical, move || {
          xrf_profiler::scope!("read spawn");

          let spawn: Option<WorldLevelSpawn> = reader
            .read_spawn()
            .inspect_err(|error| log::warn!("The level's spawned objects cannot be drawn: {error}"))
            .ok();

          let _ = sender.send(spawn);
        });
      },
    );

    ObjectOrigin::Spawn(Some(receiver))
  }

  /// Places the objects of `provider` from the next frame instead of the current ones.
  ///
  /// Replacing the level's spawn drops every model. Replacing another provider merges the new objects as in any frame,
  /// so those listed again keep their models.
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

  /// Reloads every model and object from `source`, a newer source of the same level; current objects are removed with
  /// the next updates.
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

  /// Removes every model and object from the scene, and forgets what was wanted and read.
  fn clear(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation) {
    for object in self.wanted.iter_mut() {
      if let Some(handle) = object.standing.take() {
        Self::let_go(&mut self.object_handles, animation, handle);
      }
    }

    self.wanted.clear();
    self.resident_models.clear();
    self.is_awaiting_models = false;
    self.blend.clear();
    self.estimates.clear();
    self.models.clear(updates, &self.source, &self.workers);
  }

  /// Returns whether the origin has replied, every visual and object light was read or failed, every object has its
  /// first lighting estimate, and none waits for its model's textures or skeleton; a repeated estimate does not count.
  ///
  /// While no viewport shows the scene, a host is not read, so only the preloaded models and lights count.
  pub(crate) fn is_done(&self) -> bool {
    let is_read: bool = match &self.origin {
      ObjectOrigin::Unread => false,
      ObjectOrigin::Spawn(reading) => reading.is_none(),
      ObjectOrigin::Host { revision, .. } => revision.is_some() || !self.is_shown,
    };

    is_read
      && !self.is_awaiting_models
      && self.models.is_done()
      && self.lights.is_done()
      && self
        .wanted
        .iter()
        .all(|object| !matches!(object.lighting, ObjectLighting::Estimating(_)))
  }

  /// Returns the number of models posted or failed, and the number requested so far.
  pub(crate) fn count_models(&self) -> (u32, u32) {
    self.models.count()
  }

  /// Returns the number of lighting estimates requested so far.
  #[cfg(test)]
  pub(crate) fn count_estimate_requests(&self) -> u32 {
    self.estimates.count_requested()
  }

  /// Returns the objects the origin wants.
  pub(crate) fn get_wanted(&self) -> &WantedObjects {
    &self.wanted
  }

  /// Lists unreadable visuals and refused models so far.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    self.models.list_failures()
  }

  /// Drops each model the scene refused with its objects, and records it as failed so no object uses it again.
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

      self.is_unsettled = true;
    }
  }

  /// Takes in the models whose textures the scene uploaded or failed.
  pub(crate) fn settle_models(&mut self, settled: &[ProxyHandle<RenderModel>]) {
    self.models.settle(settled);
    self.is_unsettled |= self.is_awaiting_models && !settled.is_empty();
  }

  /// Posts this frame's changes: new wants of the origin, a few finished models, lighting, and objects placed or
  /// removed.
  ///
  /// `light_handles` allocates the lights of the objects.
  pub(crate) fn stream(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    context: StreamingContext<'_>,
    light_handles: &mut ProxyAllocator<RenderPlacedLight>,
  ) {
    let StreamingContext { now, step, hidden, .. } = context;

    self.read_origin(updates, animation, context);
    self.lights.post(updates, light_handles);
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
      // Repeated while it places parents that attached objects wait for, so both appear in one frame.
      while self.settle(updates, animation) {}

      if self.is_shown {
        let used: HashSet<&WorldObjectModel> = self
          .wanted
          .iter()
          .map(|object| &object.model)
          .chain(&self.resident_models)
          .collect();

        self.models.find_unused(&used, now);
      }
    }

    if self.is_shown {
      self.models.let_go_unused(updates, now);
    }

    self.attach_objects(updates, animation);
    // Last, so an object placed this frame is posed from its first one.
    self.cue_cycles(animation);
    self.stand_poses(animation);
  }

  /// Takes the spawn once read, or reads the provider's frame: moves launched objects toward their sockets, merges
  /// changed objects and applies transforms.
  ///
  /// All transform updates are posted in one batch.
  fn read_origin(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    context: StreamingContext<'_>,
  ) {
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

        let read: WorldObjectRead = provider.read(context.now, *revision, frame);

        if let Some(camera) = context.camera {
          self.launch_offsets.apply(
            frame,
            &mut AnchorPlaces {
              objects: &self.wanted,
              animation,
              source: &self.source,
              camera,
            },
          );
        }

        if let WorldObjectRead::Changed { revision: changed } = read {
          *revision = Some(changed);
          self.lights.merge(frame.object_lights.drain(..));
          self.merge(updates, animation, &mut updated);
        }

        self.apply_transforms(&mut updated);
      }
    }

    if !updated.is_empty() {
      for moved in &updated {
        animation.place(moved.handle, moved.transform);
      }

      updates.push(RenderSceneUpdate::UpdateTransforms(updated));
    }
  }

  /// Cues this frame's provider cycles on the placed animated objects; other keys are ignored.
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

  /// Applies this frame's provider bones to the placed animated objects; other keys are ignored.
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

  /// Returns the provider's grass benders and shots this frame; empty for the level's spawn.
  pub(crate) fn list_grass(&self) -> HostedGrass<'_> {
    match &self.origin {
      ObjectOrigin::Host { frame, .. } => HostedGrass {
        benders: &frame.grass_benders,
        shots: &frame.grass_shots,
      },
      ObjectOrigin::Unread | ObjectOrigin::Spawn(_) => HostedGrass::default(),
    }
  }

  /// Returns the provider's effects and lights this frame; empty for the level's spawn.
  pub(crate) fn list_effects(&self) -> HostedEffects<'_> {
    match &self.origin {
      ObjectOrigin::Host { frame, .. } => HostedEffects {
        is_restart: frame.is_effects_restart,
        effects: &frame.effects,
        sustained: &frame.sustained_effects,
        lights: &frame.lights,
      },
      ObjectOrigin::Unread | ObjectOrigin::Spawn(_) => HostedEffects::default(),
    }
  }

  /// Returns the provider's sounds that last this frame; empty for the level's spawn.
  pub(crate) fn list_sounds(&self) -> &[WorldHostSustainedSound] {
    match &self.origin {
      ObjectOrigin::Host { frame, .. } => &frame.sustained_sounds,
      ObjectOrigin::Unread | ObjectOrigin::Spawn(_) => &[],
    }
  }

  /// Attaches each placed attached object to its parent's bone, at its offset this frame, and lights it as its parent
  /// is lit, posting the changed ones in one batch.
  fn attach_objects(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation) {
    let mut lit: Vec<StaticObjectLighting> = Vec::new();

    for index in 0..self.wanted.count() {
      let Some((parent, lighting)) = self
        .wanted
        .find_parent(index)
        .and_then(|parent| Some((parent.standing?, parent.place.lighting)))
      else {
        continue;
      };
      let Some(object) = self.wanted.get_mut(index) else {
        continue;
      };
      let (Some(handle), Some(attachment)) = (object.standing, object.attachment.as_ref()) else {
        continue;
      };

      animation.attach(handle, parent, attachment, object.place.transform);

      if object.place.lighting != lighting {
        object.place.lighting = lighting;
        lit.push(StaticObjectLighting { handle, lighting });
      }
    }

    if !lit.is_empty() {
      updates.push(RenderSceneUpdate::UpdateLighting(lit));
    }
  }

  /// Applies this frame's provider transforms to movable objects, placed or not, and to the lights they give, and
  /// requests new lighting for those far from their last estimate; static objects and unknown keys are ignored.
  fn apply_transforms(&mut self, updated: &mut Vec<StaticObjectTransform>) {
    let Self {
      origin,
      wanted,
      models,
      estimates,
      lights,
      ..
    } = self;
    let ObjectOrigin::Host { frame, .. } = origin else {
      return;
    };

    for moved in frame.transforms.drain(..) {
      lights.follow(&moved);

      if let Some(object) = wanted.find_mut(moved.key)
        && object.follow(moved, updated)
      {
        estimates.relight(object, models);
      }
    }
  }

  /// Adds every spawn object to the wanted list, keyed by index, and reads its visuals in order.
  fn want_spawn(&mut self, spawn: WorldLevelSpawn) {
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

  /// Reads `models` before the host lists the objects that use them, at the detail of the host's own reads.
  ///
  /// An unused model already read gets a full [`ObjectModels::UNUSED_GRACE`] again.
  pub(crate) fn preload_models(&mut self, models: &[WorldObjectModel]) {
    self.is_unsettled |= self.models.preload(models);
  }

  /// Reads the lights of the host's objects again from `source`, a newer source of the same level.
  pub(crate) fn reload_lights(&mut self, source: &Arc<dyn WorldLevelSource>) {
    self.lights.reload(source);
  }

  /// Reads `lights` before the host lists the objects that give them.
  pub(crate) fn preload_lights(&mut self, lights: &[WorldObjectLight]) {
    self.lights.preload(lights);
  }

  /// Returns the model of each spawn visual in order; a spawned object is posed by its visual's own `idle`.
  fn name_spawn_models(spawn: &WorldLevelSpawn) -> Vec<WorldObjectModel> {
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

  /// Merges the provider's objects into the wanted list in one ascending walk.
  ///
  /// Missing keys are removed and new ones are wanted and read, as are the resident models. A movable object that only
  /// moved goes to `updated`; any other change re-places the object.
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
      resident_models,
      source,
      ..
    } = self;
    let ObjectOrigin::Host { frame, .. } = origin else {
      return;
    };

    std::mem::swap(resident_models, &mut frame.resident_models);
    // A model no longer kept is found unused by the next pass.
    *is_unsettled |= *resident_models != frame.resident_models;

    for model in resident_models.iter() {
      models.ask(model);

      if model.is_animated {
        animation.preload_skeleton(source, &model.visual);
      }
    }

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

  /// Drops a placed object's handle and pose when the scene removes it with its model or never took it.
  fn let_go(
    handles: &mut ProxyAllocator<RenderObject>,
    animation: &mut LevelAnimation,
    handle: ProxyHandle<RenderObject>,
  ) {
    animation.remove(handle);
    handles.free(handle);
  }

  /// Removes a placed object from the scene.
  fn take_out(
    handles: &mut ProxyAllocator<RenderObject>,
    animation: &mut LevelAnimation,
    updates: &mut Vec<RenderSceneUpdate>,
    handle: ProxyHandle<RenderObject>,
  ) {
    Self::let_go(handles, animation, handle);
    updates.push(RenderSceneUpdate::RemoveObject(handle));
  }

  /// Sets whether a viewport shows the scene, which allows host reads and the release of unused models.
  ///
  /// Becoming shown makes the objects settle again, which finds the preloaded models no object took.
  pub(crate) fn set_shown(&mut self, is_shown: bool) {
    self.is_unsettled |= is_shown && !self.is_shown;
    self.is_shown = is_shown;
  }

  /// Sets whether the host covers the picture, which raises the number of models posted per frame and places objects
  /// before their textures and skeletons arrive.
  pub(crate) fn set_covered(&mut self, is_covered: bool) {
    self.models.set_covered(is_covered);
    self.is_unsettled |= is_covered && self.is_awaiting_models;
  }

  /// Sets whether everything the level opens with has been resident once, after which objects wait for their textures
  /// and skeletons.
  pub(crate) fn set_opened(&mut self, is_opened: bool) {
    self.is_opened = is_opened;
  }

  /// Takes the lighting estimated since the last frame.
  fn take_estimates(&mut self) {
    self.is_unsettled |= self.blend.take(&mut self.wanted, self.estimates.take());
  }

  /// Places each wanted object whose model, lighting, group and parent are ready, removes newly hidden ones, and
  /// requests lighting for objects waiting only on it.
  ///
  /// First-person and attached objects need no estimate. Returns whether another pass may place more: an attached
  /// object still waits for its parent and this pass placed any object, which may be that parent. The pass repeats next
  /// frame while an object waits for a skeleton. One whose parent lacks the bone is not drawn.
  fn settle(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation) -> bool {
    let is_in_play: bool = self.is_opened && !self.models.is_covered();
    let Self {
      wanted,
      models,
      estimates,
      object_handles,
      hidden_groups,
      hidden_objects,
      is_unsettled,
      is_awaiting_models,
      source,
      ..
    } = self;
    let filter: SpawnFilter<'_> = SpawnFilter {
      groups: *hidden_groups,
      objects: hidden_objects,
    };
    let (mut is_any_orphaned, mut is_any_placed, mut is_any_unread): (bool, bool, bool) = (false, false, false);

    *is_awaiting_models = false;

    for index in 0..wanted.count() {
      let parent: Option<(ProxyHandle<RenderObject>, Option<StaticObjectHemisphere>)> = wanted
        .find_parent(index)
        .and_then(|parent| Some((parent.standing?, parent.place.lighting)));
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
        is_settled,
      }) = models.find(&object.model).filter(|_| is_shown)
      else {
        continue;
      };

      if let Some(attachment) = &object.attachment {
        let Some((parent, lighting)) = parent else {
          is_any_orphaned = true;

          continue;
        };

        match animation.find_attachment_bone(parent, &attachment.bone, source) {
          AttachmentBone::Found => object.is_bone_missing = false,
          AttachmentBone::Pending => {
            is_any_unread = true;

            continue;
          }
          AttachmentBone::Missing => {
            if !std::mem::replace(&mut object.is_bone_missing, true) {
              log::warn!(
                "Visual '{}' is not drawn: what it is attached to has no bone '{}'",
                object.model.visual,
                attachment.bone
              );
            }

            continue;
          }
        }

        object.place.lighting = lighting;
        object.lighting = ObjectLighting::Settled;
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

      if is_in_play {
        // Requested before the textures settle, so both are waited for at once.
        let is_posed: bool =
          skeleton.is_none() || !object.needs_skeleton() || animation.is_skeleton_settled(source, &object.model.visual);

        is_any_unread |= !is_posed;

        if !is_settled || !is_posed {
          *is_awaiting_models = true;

          continue;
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

    *is_unsettled |= is_any_unread;

    is_any_orphaned && is_any_placed
  }
}
