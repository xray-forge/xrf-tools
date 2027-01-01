use std::hash::{Hash, Hasher};
use std::iter::Peekable;
use std::slice::Iter;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_game_animation::CreatureMotion;
use xrf_game_loop::{LoopBlend, LoopFrame, LoopRead, LoopSnapshots};
use xrf_game_state::{GameFrame, GamePose};
use xrf_hash::FxHasher;
use xrf_math::Vector3d;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::EngineSpace;
use xrf_visual::VisualTransform;
use xrf_world::{
  WorldHostCycle, WorldHostGrassBender, WorldHostObject, WorldHostObjectLight, WorldHostTransform, WorldObjectFrame,
  WorldObjectKey, WorldObjectLight, WorldObjectMobility, WorldObjectModel, WorldObjectProvider, WorldObjectRead,
};

use crate::visual::game_creature_cycles::GameCreatureCycles;
use crate::visual::game_drawn_revision::GameDrawnRevision;
use crate::visual::game_explosions::GameExplosions;
use crate::visual::game_fallen_poses::GameFallenPoses;
use crate::visual::game_flights::GameFlights;
use crate::visual::game_item_look::GameItemLook;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;

/// Provides the online A-Life objects of one level to the world from the loop's frames.
///
/// It draws every object that is not held and has a visual (`GameObjectVisuals`), except the player, a player HUD's
/// hands, weapon and shot effects, the explosions and the trails of projectiles. It lists the light of every object
/// that is not held, with a visual or without. Movable objects are interpolated between the two latest ticks. Walking
/// creatures play the loop's cycle, and fallen ones are posed by their bones.
///
/// The world merges the objects again only when the revision changes (`get_revision`). Frames of another level are not
/// answered, so a released scene keeps its objects.
pub(crate) struct GameObjectProvider {
  snapshots: Arc<LoopSnapshots<GameFrame>>,
  object_visuals: Arc<GameObjectVisuals>,
  cycles: GameCreatureCycles,
  /// First-person hands and weapon; `None` draws none.
  player_hud: Option<Arc<GamePlayerHud>>,
  /// Explosions that go off; `None` draws none.
  explosions: Option<Arc<GameExplosions>>,
  /// Trails of the projectiles; `None` draws none.
  flights: Option<Arc<GameFlights>>,
  /// Last computed revision, `None` before any, used only by the render thread.
  seen: Mutex<Option<GameDrawnRevision>>,
  /// Latest frame of the last drawn read, against which teleports are declared; `None` before the first.
  drawn: Mutex<Option<Arc<LoopFrame<GameFrame>>>>,
  /// Drawn bones of fallen creatures, used only by the render thread.
  fallen: Mutex<GameFallenPoses>,
  /// Count of entered levels (`GameFrame::level_entered`) at the level shown.
  ///
  /// It comes from the first simulated frame, or is one past the previous level's provider.
  level: AtomicU64,
  /// Count of restores (`LoopFrame::restores`) at the frame `level` was read from; `u64::MAX` before any.
  ///
  /// A restored save keeps its own count of entered levels, so a new restore reads `level` again.
  restores: AtomicU64,
  /// Whether the next read ends the effects the world plays (`forget_effects`).
  is_effects_restart: AtomicBool,
}

impl GameObjectProvider {
  /// Creates a provider of `snapshots`' objects, for the level of the first simulated frame.
  pub(crate) fn new(snapshots: Arc<LoopSnapshots<GameFrame>>, object_visuals: Arc<GameObjectVisuals>) -> Self {
    Self {
      snapshots,
      object_visuals,
      cycles: GameCreatureCycles::new(),
      player_hud: None,
      explosions: None,
      flights: None,
      seen: Mutex::new(None),
      drawn: Mutex::new(None),
      fallen: Mutex::default(),
      level: AtomicU64::new(0),
      restores: AtomicU64::new(u64::MAX),
      is_effects_restart: AtomicBool::new(false),
    }
  }

  /// Makes this the provider of the level entered after that of `before`.
  ///
  /// Until its first frame is published, it answers as waiting.
  pub(crate) fn following(self, before: &Self) -> Self {
    let restores: u64 = before.restores.load(Ordering::Acquire);

    if restores != u64::MAX {
      self
        .level
        .store(before.level.load(Ordering::Acquire) + 1, Ordering::Release);
      self.restores.store(restores, Ordering::Release);
    }

    self
  }

  /// Adds the first-person hands and weapon of `player_hud`.
  pub(crate) fn with_player_hud(self, player_hud: Arc<GamePlayerHud>) -> Self {
    Self {
      player_hud: Some(player_hud),
      ..self
    }
  }

  /// Adds the particles and lights of `explosions`.
  pub(crate) fn with_explosions(self, explosions: Arc<GameExplosions>) -> Self {
    Self {
      explosions: Some(explosions),
      ..self
    }
  }

  /// Adds the trails and launches of `flights`.
  pub(crate) fn with_flights(self, flights: Arc<GameFlights>) -> Self {
    Self {
      flights: Some(flights),
      ..self
    }
  }

  /// Ends every shot and explosion shown so far: the particles and lights not shown yet, and with the next read those
  /// the world plays.
  pub(crate) fn forget_effects(&self) {
    if let Some(hud) = &self.player_hud {
      hud.forget_shots();
    }

    if let Some(explosions) = &self.explosions {
      explosions.forget();
    }

    self.is_effects_restart.store(true, Ordering::Release);
  }

  /// Returns the revision of `latest` with what the player's slots hold, which the loop publishes apart from its frame.
  fn get_revision(&self, latest: &LoopFrame<GameFrame>) -> u64 {
    let mut hasher: FxHasher = FxHasher::default();

    hasher.write_u64(self.get_drawn_revision(latest));

    if let Some(hud) = &self.player_hud {
      hud.hash_equipment(&mut hasher);
    }

    hasher.finish()
  }

  /// Returns the revision of what `latest` draws, computed once per frame of the loop.
  ///
  /// It changes when a drawn object, its look, a light or the place of what does not move does.
  fn get_drawn_revision(&self, latest: &LoopFrame<GameFrame>) -> u64 {
    let mut seen: MutexGuard<'_, Option<GameDrawnRevision>> = self.seen.lock().unwrap_or_else(PoisonError::into_inner);

    if let Some(seen) = &*seen
      && seen.tick == latest.tick
      && seen.restores == latest.restores
    {
      return seen.revision;
    }

    let mut hasher: FxHasher = FxHasher::default();

    for pose in &latest.state.poses {
      let object_visual: Option<GameObjectVisual> = self.object_visuals.get_drawn(pose, latest.state.player);
      let light: Option<WorldObjectLight> = GameObjectVisuals::find_light(pose, latest.state.player);

      if object_visual.is_none() && light.is_none() {
        continue;
      }

      if let Some(object_visual) = &object_visual {
        Self::hash_visual(&mut hasher, pose, object_visual);
      }

      if let Some(light) = &light {
        hasher.write_u64(pose.id.get_raw());
        Arc::as_ptr(&light.light).hash(&mut hasher);
      }

      if object_visual.is_none_or(|object_visual| object_visual.mobility != WorldObjectMobility::Movable) {
        for value in [
          pose.position.x,
          pose.position.y,
          pose.position.z,
          pose.direction.x,
          pose.direction.y,
          pose.direction.z,
        ] {
          hasher.write_u32(value.to_bits());
        }
      }
    }

    if let Some(hand) = &latest.state.hand
      && self
        .player_hud
        .as_ref()
        .is_some_and(|hud| hud.find_drawn(&latest.state).is_some())
    {
      hand.config.hash(&mut hasher);
      hand.appearance.hash(&mut hasher);
    }

    let revision: u64 = hasher.finish();

    *seen = Some(GameDrawnRevision {
      tick: latest.tick,
      restores: latest.restores,
      revision,
    });

    revision
  }

  /// Hashes the id, visual, idle cycle, group and mobility of `pose`, what is fitted to it, and whether it walks.
  fn hash_visual(hasher: &mut FxHasher, pose: &GamePose, object_visual: &GameObjectVisual) {
    hasher.write_u64(pose.id.get_raw());
    object_visual.group.map(|group| group.get_index()).hash(hasher);
    (object_visual.mobility == WorldObjectMobility::Movable).hash(hasher);
    pose.motion.is_some().hash(hasher);
    object_visual.visual.hash(hasher);
    object_visual.pose.hash(hasher);
    pose.appearance.hash(hasher);
  }

  /// Returns the transform of `pose` in renderer space, `XFORM` of `CGameObject::net_Spawn`.
  fn get_transform(pose: &GamePose) -> Mat4 {
    Mat4::from_cols_array(
      &VisualTransform::of_spawn(&Vector3d::from(pose.position), &Vector3d::from(pose.direction)).to_matrix(),
    )
  }

  /// Appends the drawn objects of `latest` with what hangs on them, and the player HUD's hands and weapon, in ascending
  /// key order.
  fn append_objects(&self, latest: &GameFrame, objects: &mut Vec<WorldHostObject>) {
    for pose in &latest.poses {
      let Some(object_visual) = self.object_visuals.get_drawn(pose, latest.player) else {
        continue;
      };
      let look: GameItemLook<'_> = GameItemLook {
        appearance: pose.appearance.as_deref(),
        item: pose.id,
        key: WorldObjectKey::new(pose.id.get_raw()),
        group: object_visual.group,
        mobility: object_visual.mobility,
      };

      objects.push(WorldHostObject {
        key: look.key,
        pick: pose.id.get_index(),
        model: WorldObjectModel {
          visual: object_visual.visual,
          pose: object_visual.pose,
          is_animated: GameObjectVisuals::is_posed(pose),
        },
        transform: Self::get_transform(pose),
        attachment: None,
        bone_visibility: look.list_bone_visibility(),
        group: object_visual.group,
        mobility: object_visual.mobility,
      });
      look.append_attachments(objects);
    }

    if let Some(hud) = &self.player_hud {
      hud.append_objects(latest, objects);
    }

    // The poses are ordered by slot, but the world needs ascending raw keys, whose high part is the generation.
    objects.sort_unstable_by_key(|object| object.key);
  }

  /// Appends the light of each object of `latest` that gives one.
  fn append_object_lights(latest: &GameFrame, lights: &mut Vec<WorldHostObjectLight>) {
    lights.extend(latest.poses.iter().filter_map(|pose| {
      Some(WorldHostObjectLight {
        key: WorldObjectKey::new(pose.id.get_raw()),
        light: GameObjectVisuals::find_light(pose, latest.player)?,
        transform: Self::get_transform(pose),
      })
    }));
  }

  /// Appends the transform of each drawn movable object at `now`, and the bones of fallen ones.
  ///
  /// Transforms are blended between the ticks of `read`, or are the latest while the loop stands still. An object that
  /// teleported since the previous drawn frame, or is new in the latest one, is marked a teleport and not blended.
  /// After a restore, every object is.
  fn append_transforms(&self, read: &LoopRead<GameFrame>, now: Instant, frame: &mut WorldObjectFrame) {
    let WorldObjectFrame { transforms, poses, .. } = frame;
    let is_paused: bool = read.is_paused;
    let mut drawn: MutexGuard<'_, Option<Arc<LoopFrame<GameFrame>>>> =
      self.drawn.lock().unwrap_or_else(PoisonError::into_inner);
    let mut fallen: MutexGuard<'_, GameFallenPoses> = self.fallen.lock().unwrap_or_else(PoisonError::into_inner);
    let is_restored: bool =
      read.is_restored() || drawn.as_ref().is_some_and(|drawn| read.latest.is_restored_since(drawn));
    // The drawn frame is older when ticks passed undrawn; the previous one is older when the same two ticks are drawn
    // again.
    let since: &LoopFrame<GameFrame> = drawn
      .as_deref()
      .filter(|drawn| drawn.tick < read.previous.tick)
      .unwrap_or(&read.previous);
    let mut previous: Peekable<Iter<'_, GamePose>> = read.previous.state.poses.iter().peekable();
    let mut earlier: Peekable<Iter<'_, GamePose>> = since.state.poses.iter().peekable();

    for pose in &read.latest.state.poses {
      if self.object_visuals.get_mobility(pose, read.latest.state.player) != Some(WorldObjectMobility::Movable) {
        continue;
      }

      let before: Option<&GamePose> = Self::find_pose(&mut previous, pose);
      let is_teleport: bool = is_restored
        || before.is_none()
        || Self::find_pose(&mut earlier, pose).is_none_or(|earlier| pose.find_teleport_since(earlier).is_some());
      let before: Option<&GamePose> = before.filter(|_| !is_teleport && !is_paused);
      let key: WorldObjectKey = WorldObjectKey::new(pose.id.get_raw());
      let transform: Mat4 = match before {
        Some(before) => Self::get_transform(&before.blend(pose, read.alpha)),
        None => Self::get_transform(pose),
      };

      transforms.push(WorldHostTransform {
        key,
        transform,
        is_teleport,
      });

      if let Some(bones) = &pose.bones {
        poses.push(fallen.draw(
          key,
          transform,
          before.and_then(|before| before.bones.as_ref()),
          bones,
          read.alpha,
        ));
      }
    }

    fallen.finish();

    *drawn = Some(Arc::clone(&read.latest));

    if let Some(hud) = &self.player_hud {
      hud.append_transforms(&read.latest.state, now, is_paused, transforms);
    }
  }

  /// Returns the pose of `pose`'s object among `poses`, or `None` when its slot is empty or holds another object.
  ///
  /// `poses` is advanced by slot, so calls must come in slot order.
  fn find_pose<'a>(poses: &mut Peekable<Iter<'a, GamePose>>, pose: &GamePose) -> Option<&'a GamePose> {
    let slot: u32 = pose.id.get_index();

    while poses.next_if(|before| before.id.get_index() < slot).is_some() {}

    poses
      .next_if(|before| before.id.get_index() == slot)
      .filter(|before| before.id == pose.id)
  }

  /// Appends the motions of each drawn creature that walks, from the latest frame of `read`. The rates are zero while
  /// paused.
  fn append_cycles(&self, read: &LoopRead<GameFrame>, cycles: &mut Vec<WorldHostCycle>) {
    let is_paused: bool = read.is_paused;

    for pose in &read.latest.state.poses {
      let Some(motion): Option<&CreatureMotion> = pose.motion.as_ref().filter(|_| {
        self
          .object_visuals
          .get_mobility(pose, read.latest.state.player)
          .is_some()
      }) else {
        continue;
      };

      self
        .cycles
        .append(WorldObjectKey::new(pose.id.get_raw()), motion, is_paused, cycles);
    }

    if let Some(hud) = &self.player_hud {
      hud.append_cycles(&read.latest.state, is_paused, cycles);
    }
  }

  /// Appends the place of each living creature on its feet as a grass bender. The player bends the grass as the camera.
  fn append_grass_benders(&self, latest: &GameFrame, benders: &mut Vec<WorldHostGrassBender>) {
    benders.extend(
      latest
        .poses
        .iter()
        .filter(|pose| pose.bones.is_none() && pose.motion.as_ref().is_some_and(|motion| !motion.cycle.is_death()))
        .filter(|pose| self.object_visuals.get_mobility(pose, latest.player).is_some())
        .map(|pose| WorldHostGrassBender {
          key: pose.id.get_raw(),
          position: EngineSpace::mirror(pose.position),
        }),
    );
  }
}

impl WorldObjectProvider for GameObjectProvider {
  /// Reads the drawn objects at `now` from one read of the loop, or waits before the first loop frame.
  fn read(&self, now: Instant, known: Option<u64>, frame: &mut WorldObjectFrame) -> WorldObjectRead {
    let Some(read): Option<LoopRead<GameFrame>> = self.snapshots.read(now) else {
      return WorldObjectRead::Waiting;
    };

    let entered: u64 = u64::from(read.latest.state.level_entered);

    if self.restores.swap(read.latest.restores, Ordering::AcqRel) != read.latest.restores {
      self.level.store(entered, Ordering::Release);
    }

    // The frame belongs to another level: a newly entered one not shown yet, or one the released scene never held.
    if self.level.load(Ordering::Acquire) != entered {
      return WorldObjectRead::Waiting;
    }

    let revision: u64 = self.get_revision(&read.latest);
    let answer: WorldObjectRead = if known == Some(revision) {
      WorldObjectRead::Unchanged
    } else {
      self.append_objects(&read.latest.state, &mut frame.objects);
      Self::append_object_lights(&read.latest.state, &mut frame.object_lights);

      if let Some(hud) = &self.player_hud {
        hud.append_resident_models(&mut frame.resident_models);
      }

      if let Some(flights) = &self.flights {
        flights.append_resident_models(&mut frame.resident_models);
      }

      WorldObjectRead::Changed { revision }
    };

    self.append_transforms(&read, now, frame);
    self.append_cycles(&read, &mut frame.cycles);
    self.append_grass_benders(&read.latest.state, &mut frame.grass_benders);
    // Taken before the effects, so those started after the restart outlive it.
    frame.is_effects_restart = self.is_effects_restart.swap(false, Ordering::AcqRel);

    if let Some(hud) = &self.player_hud {
      hud.take_effects(&mut frame.effects);
      hud.append_lights(&read.latest.state, read.drawn_time, &mut frame.lights);
      hud.take_grass_shots(&read.latest.state, &mut frame.grass_shots);
    }

    if let Some(explosions) = &self.explosions {
      explosions.take_effects(&mut frame.effects);
      explosions.append_lights(read.drawn_time, &mut frame.lights);
    }

    if let Some(flights) = &self.flights {
      flights.append_trails(&read.latest.state, frame);
    }

    if let Some(hud) = &self.player_hud {
      GameFlights::append_launches(
        &read.latest.state,
        hud,
        |tick| read.drawn_time.saturating_sub(self.snapshots.get_time_of(tick)),
        &mut frame.launches,
      );
    }

    answer
  }
}
