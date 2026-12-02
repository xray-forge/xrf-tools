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

use crate::host::object::world_fed_object::WorldFedObject;
use crate::host::object::world_fed_transform::WorldFedTransform;
use crate::host::object::world_object_feed::WorldObjectFeed;
use crate::host::object::world_object_key::WorldObjectKey;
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

/// The objects a scene stands, by key, whichever origin wants them: the level's own spawn, read once, or a host's feed,
/// read once a frame. Each visual they stand as is read once by name and pose and posted as a model; an object stands
/// once its model is in, its lighting settled and its group shown, and leaves when its origin stops wanting it or its
/// group is hidden. A fed object is lit by an estimate where it stands, a spawned one as the level's source lit it.
pub(crate) struct LevelObjects {
  source: Arc<dyn WorldLevelSource>,
  workers: RenderWorkers,
  origin: ObjectOrigin,
  /// Every object the origin wants, keys ascending.
  wanted: Vec<WantedObject>,
  /// What a merge builds the next wanted list in, swapped with it, so a merge allocates nothing once grown.
  merged: Vec<WantedObject>,
  /// Every model an object was wanted as, by visual and pose.
  // todo: let a model go once no wanted object stands as it; it stays posted until the scene clears, so a feed whose
  // objects come and go only grows it.
  models: HashMap<ModelName, ObjectModel>,
  reader: ModelReader,
  /// How the level's source lit its own spawned objects, by their index, as their models' batches came.
  spawn_lighting: HashMap<u32, RenderSpawnLighting>,
  model_handles: ProxyAllocator<StaticModelProxy>,
  object_handles: ProxyAllocator<StaticObjectProxy>,
  /// The spawn groups left out of the scene.
  hidden_groups: HiddenSpawnGroups,
  /// The objects left out of it one by one, by the name picks know them by, ascending.
  hidden_objects: Vec<u32>,
  /// The models the scene could not take in, which no object stands as.
  failed_models: Vec<RenderLoadFailure>,
  /// Whether something changed that may stand an object or take one out: a pass over the wanted list is due.
  is_unsettled: bool,
}

impl LevelObjects {
  /// Models posted at most in one frame.
  const MODELS_PER_FRAME: usize = 16;

  /// Starts reading the level's own spawn from `source` on the workers.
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

  /// Stands what `feed` answers from the next frame on in place of whatever stood: every model goes, with the objects
  /// standing as them, and is read again as the feed names it.
  pub(crate) fn feed(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    feed: Arc<dyn WorldObjectFeed>,
  ) {
    self.clear(updates, animation);
    self.origin = ObjectOrigin::Fed {
      feed,
      revision: None,
      read: Vec::new(),
      transforms: Vec::new(),
      estimates: ObjectEstimates::start(&self.source, &self.workers),
    };
  }

  /// Reads every model and every object's place again from `source`, a next source of the same level: what stood
  /// goes with the next frame's posts, the spawn is read again, and a feed is read whole again.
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
      ObjectOrigin::Fed {
        feed, read, transforms, ..
      } => ObjectOrigin::Fed {
        feed,
        revision: None,
        read,
        transforms,
        estimates: ObjectEstimates::start(&self.source, &self.workers),
      },
    };
  }

  /// Takes every model out of the scene, with every object standing as it, and forgets what was wanted and read.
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

  /// Whether the origin has answered, every visual it named is read or could not be, and every fed object's lighting
  /// is estimated.
  pub(crate) fn is_done(&self) -> bool {
    let is_read: bool = match &self.origin {
      ObjectOrigin::Spawn(reading) => reading.is_none(),
      ObjectOrigin::Fed {
        revision, estimates, ..
      } => revision.is_some() && estimates.is_idle(),
    };

    is_read && self.reader.is_done()
  }

  /// The visuals that could not be read, and the models the scene could not take in, so far.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    let mut failures: Vec<RenderLoadFailure> = self.reader.list_failures();

    failures.extend_from_slice(&self.failed_models);

    failures
  }

  /// Forgets each model the scene could not take in, with every object standing as it, which the scene never took in
  /// either, and records it failed: no object stands as it again.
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

  /// Posts this frame's changes: what the origin wants now, the models the workers finished (a few a frame), the
  /// lighting estimated, and each object stood or taken out as these and `hidden` decide.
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

  /// Takes the spawn once read, or reads the feed, merging what it answers when it changed, then updates the transforms
  /// of its movable objects where it reads them this frame; every transform update the frame made is posted in one
  /// batch.
  fn read_origin(&mut self, updates: &mut Vec<RenderSceneUpdate>, animation: &mut LevelAnimation, now: Instant) {
    let mut updated: Vec<StaticObjectTransform> = Vec::new();

    match &mut self.origin {
      ObjectOrigin::Spawn(reading) => {
        if let Some(spawn) = take_answer(reading, "spawn").flatten() {
          self.want_spawn(spawn);
        }
      }
      ObjectOrigin::Fed {
        feed, revision, read, ..
      } => {
        read.clear();

        if let WorldObjectRead::Changed { revision: changed } = feed.read(now, *revision, read) {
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

  /// Updates the transform of each movable object the feed reads one for this frame, standing or not yet: a static
  /// one, or a key no object has, is let be.
  fn read_transforms(&mut self, now: Instant, updated: &mut Vec<StaticObjectTransform>) {
    let Self { origin, wanted, .. } = self;
    let ObjectOrigin::Fed { feed, transforms, .. } = origin else {
      return;
    };

    transforms.clear();
    feed.read_transforms(now, transforms);

    for WorldFedTransform {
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

  /// Updates a movable object's transform to `transform`, posting the update where it stands; a static one is let be.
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

  /// Wants every object of the level's spawn, keyed by its index, and reads every visual it names, in its order.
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

  /// Merges what the feed appended into the wanted list in one walk over both, keys ascending: a key gone takes its
  /// object out, a new one is wanted and its visual read, a movable one whose transform alone changed takes a transform
  /// update into `updated`, and one whose visual, place, group or mobility changed stands again.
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
    let ObjectOrigin::Fed { read, .. } = origin else {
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

    for fed in read.drain(..) {
      while let Some(gone) = before.next_if(|object| object.key < fed.key) {
        release(gone, is_unsettled);
      }

      match before.next_if(|object| object.key == fed.key) {
        Some(same) if Self::is_unchanged(&same, &fed) => merged.push(same),
        Some(mut same) if Self::is_transform_changed(&same, &fed) => {
          Self::update_transform(&mut same, fed.transform, false, updated);
          merged.push(same);
        }
        same => {
          if let Some(same) = same {
            release(same, is_unsettled);
          }

          let group: u32 = Self::get_group_index(&fed);
          let model: ModelName = ModelName {
            visual: fed.visual,
            pose: fed.pose,
          };

          if !models.contains_key(&model) {
            models.insert(model.clone(), ObjectModel::Reading);
            reader.ask(model.clone());
          }

          *is_unsettled = true;
          merged.push(WantedObject {
            key: fed.key,
            place: StaticModelPlace {
              object: fed.pick,
              transform: fed.transform,
              lighting: None,
              group,
              mobility: fed.mobility.into(),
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

  /// Whether a wanted object is what the feed answers for its key still: the same visual, pose, place, group and
  /// mobility.
  fn is_unchanged(object: &WantedObject, fed: &WorldFedObject) -> bool {
    Self::is_same_but_place(object, fed) && object.place.transform == fed.transform
  }

  /// Whether a movable wanted object is what the feed answers for its key but where it stands, which takes a transform
  /// update.
  fn is_transform_changed(object: &WantedObject, fed: &WorldFedObject) -> bool {
    object.place.mobility == StaticModelMobility::Movable && Self::is_same_but_place(object, fed)
  }

  /// Whether a wanted object has the visual, pose, pick, group and mobility the feed answers for its key.
  fn is_same_but_place(object: &WantedObject, fed: &WorldFedObject) -> bool {
    (Arc::ptr_eq(&object.model.visual, &fed.visual) || object.model.visual == fed.visual)
      && object.model.pose == fed.pose
      && object.place.object == fed.pick
      && object.place.group == Self::get_group_index(fed)
      && object.place.mobility == StaticModelMobility::from(fed.mobility)
  }

  /// The visibility group a fed object stands in, from one; zero, always shown, for one no spawn group holds.
  fn get_group_index(fed: &WorldFedObject) -> u32 {
    fed.group.map_or(0, |group| group.get_index())
  }

  /// Lets go of a standing object's handle and stops posing it, where the scene takes it out without being told: with
  /// its model, or never having taken it in.
  fn let_go(
    handles: &mut ProxyAllocator<StaticObjectProxy>,
    animation: &mut LevelAnimation,
    handle: ProxyHandle<StaticObjectProxy>,
  ) {
    animation.remove(handle);
    handles.free(handle);
  }

  /// Lets go of a standing object and tells the scene to take it out.
  fn take_out(
    handles: &mut ProxyAllocator<StaticObjectProxy>,
    animation: &mut LevelAnimation,
    updates: &mut Vec<RenderSceneUpdate>,
    handle: ProxyHandle<StaticObjectProxy>,
  ) {
    Self::let_go(handles, animation, handle);
    updates.push(RenderSceneUpdate::RemoveObject(handle));
  }

  /// Posts the models the workers finished, a few a frame, keeping the lighting their batches brought for the spawn's
  /// objects.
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

  /// Settles the lighting of each fed object whose estimate came back where it still stands.
  fn take_estimates(&mut self) {
    let ObjectOrigin::Fed { estimates, .. } = &mut self.origin else {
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

  /// Stands each wanted object whose model is in, whose lighting is settled and whose group is shown, takes out each
  /// standing one now hidden, and asks the lighting of each fed one ready but for it.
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
          ObjectOrigin::Fed { estimates, .. } => {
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
