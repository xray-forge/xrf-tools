use std::hash::{Hash, Hasher};
use std::iter::Peekable;
use std::slice::Iter;
use std::sync::atomic::{AtomicU64, Ordering};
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
  WorldHostCycle, WorldHostGrassBender, WorldHostObject, WorldHostTransform, WorldObjectFrame, WorldObjectKey,
  WorldObjectMobility, WorldObjectModel, WorldObjectProvider, WorldObjectRead,
};

use crate::visual::game_creature_cycles::GameCreatureCycles;
use crate::visual::game_fallen_poses::GameFallenPoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;

/// World provider of online A-Life objects from the loop frames: each unheld object wearing a visual, keyed by id and
/// picked by slot and stood as `GameObjectVisuals` says, a creature in the visual it is hit in; the player, seen in
/// first person, is not. Its revision hashes what stands and how, and where static objects stand, once per tick, so the
/// world merges only when objects switch, are created, change dress, a static one moves, or one is picked up or
/// dropped. Movable objects are drawn between the two latest ticks, as the actor view is, and a creature that walks
/// plays the cycle the loop chose for it, held still while the game is paused, or lies by the bones its fall left.
/// Given a player hud, the hands and the firearm drawn stand in first person over them, the weapon section counted in
/// the revision, with what its shots leave at the muzzle. Living creatures that walk and the player's shots bend the
/// grass. None of it reaches game state. One is made for each level shown, and declares each object's teleport since
/// the frame it drew before. It answers only frames of its own level, so a scene let go keeps the objects it stood
/// with, and the level left draws none of the next while the view swaps them.
pub(crate) struct GameObjectProvider {
  snapshots: Arc<LoopSnapshots<GameFrame>>,
  object_visuals: Arc<GameObjectVisuals>,
  cycles: GameCreatureCycles,
  /// The player's first-person hands and weapon, drawn over the objects; `None` draws none.
  player_hud: Option<Arc<GamePlayerHud>>,
  /// Tick of the last computed revision (`u64::MAX` before any) and that revision. Only the render thread reads the
  /// snapshots, so both are written together.
  seen_tick: AtomicU64,
  seen_revision: AtomicU64,
  /// The latest frame of the last read drawn, which a teleport is told since; `None` before the first.
  drawn: Mutex<Option<Arc<LoopFrame<GameFrame>>>>,
  /// The bones of those off their feet as last drawn; only the render thread reads and writes them.
  fallen: Mutex<GameFallenPoses>,
  /// Levels entered (`GameFrame::level_entered`) when the level it shows was, as its first simulated frame said or the
  /// provider of the level shown before plus one.
  level: AtomicU64,
  /// Saves put in place (`LoopFrame::restores`) as of the frame `level` was read by; `u64::MAX` before any. A save
  /// goes in place on the level shown, counting the levels it entered as its game did, so a new count binds the level
  /// anew.
  restores: AtomicU64,
}

impl GameObjectProvider {
  /// Creates a provider of online objects from `snapshots`, drawn as `object_visuals` says, of the level its first
  /// simulated frame stands on.
  pub(crate) fn new(snapshots: Arc<LoopSnapshots<GameFrame>>, object_visuals: Arc<GameObjectVisuals>) -> Self {
    Self {
      snapshots,
      object_visuals,
      cycles: GameCreatureCycles::new(),
      player_hud: None,
      seen_tick: AtomicU64::new(u64::MAX),
      seen_revision: AtomicU64::new(0),
      drawn: Mutex::new(None),
      fallen: Mutex::default(),
      level: AtomicU64::new(0),
      restores: AtomicU64::new(u64::MAX),
    }
  }

  /// The same provider of the level entered after the one `before` shows, answering the frames still published of that
  /// level as waiting.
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

  /// The same provider drawing the player's first-person hands and weapon as `player_hud` places them.
  pub(crate) fn with_player_hud(self, player_hud: Arc<GamePlayerHud>) -> Self {
    Self {
      player_hud: Some(player_hud),
      ..self
    }
  }

  /// Returns the revision at `latest`'s tick, computed once per tick and stable while nothing that stands changes or a
  /// static object moves.
  fn get_revision(&self, latest: &LoopFrame<GameFrame>) -> u64 {
    if self.seen_tick.load(Ordering::Relaxed) == latest.tick {
      return self.seen_revision.load(Ordering::Relaxed);
    }

    let mut hasher: FxHasher = FxHasher::default();

    for pose in &latest.state.poses {
      let Some(object_visual) = self.object_visuals.get_drawn(pose, latest.state.player) else {
        continue;
      };

      Self::hash_visual(&mut hasher, pose, &object_visual);

      if object_visual.mobility != WorldObjectMobility::Movable {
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

    if let Some((hand, _, _)) = self.player_hud.as_ref().and_then(|hud| hud.find_drawn(&latest.state)) {
      hand.section.hash(&mut hasher);
    }

    let revision: u64 = hasher.finish();

    self.seen_revision.store(revision, Ordering::Relaxed);
    self.seen_tick.store(latest.tick, Ordering::Relaxed);

    revision
  }

  /// Feeds `hasher` what stands for `pose`: its id, visual, posing cycle, group, mobility and whether it walks.
  fn hash_visual(hasher: &mut FxHasher, pose: &GamePose, object_visual: &GameObjectVisual) {
    hasher.write_u64(pose.id.get_raw());
    object_visual.group.map(|group| group.get_index()).hash(hasher);
    (object_visual.mobility == WorldObjectMobility::Movable).hash(hasher);
    pose.motion.is_some().hash(hasher);
    object_visual.visual.hash(hasher);
    object_visual.pose.hash(hasher);
  }

  /// Returns the display transform where `pose` stands: `CGameObject::net_Spawn`'s `XFORM` in renderer space.
  fn get_transform(pose: &GamePose) -> Mat4 {
    Mat4::from_cols_array(
      &VisualTransform::of_spawn(&Vector3d::from(pose.position), &Vector3d::from(pose.direction)).to_matrix(),
    )
  }

  /// Appends every unheld object of `latest` with an object visual, and the player hud's hands and weapon, keys
  /// ascending.
  fn append_objects(&self, latest: &GameFrame, objects: &mut Vec<WorldHostObject>) {
    objects.extend(latest.poses.iter().filter_map(|pose| {
      let object_visual: GameObjectVisual = self.object_visuals.get_drawn(pose, latest.player)?;

      Some(WorldHostObject {
        key: WorldObjectKey::new(pose.id.get_raw()),
        pick: pose.id.get_index(),
        model: WorldObjectModel {
          visual: object_visual.visual,
          pose: object_visual.pose,
          is_animated: pose.motion.is_some(),
        },
        transform: Self::get_transform(pose),
        attachment: None,
        bone_visibility: Vec::new(),
        group: object_visual.group,
        mobility: object_visual.mobility,
      })
    }));

    if let Some(hud) = &self.player_hud {
      hud.append_objects(latest, objects);
    }

    // The poses are in id order, slot first; the world takes keys ascending by their raw value, generation first.
    objects.sort_unstable_by_key(|object| object.key);
  }

  /// Appends each drawn movable object's transform as `read` draws it at `now`, in one walk over the frames' poses:
  /// blended a tick behind by the frames' factor, or the latest pose while the loop stands still. One teleported since
  /// the frame drawn before, on a tick no frame drew included, or only in the latest, snaps there as a teleport, as
  /// every object does across a load. One off its feet goes with the bones it lies by.
  fn append_transforms(&self, read: &LoopRead<GameFrame>, now: Instant, frame: &mut WorldObjectFrame) {
    let WorldObjectFrame { transforms, poses, .. } = frame;
    let is_paused: bool = read.is_paused;
    let mut drawn: MutexGuard<'_, Option<Arc<LoopFrame<GameFrame>>>> =
      self.drawn.lock().unwrap_or_else(PoisonError::into_inner);
    let mut fallen: MutexGuard<'_, GameFallenPoses> = self.fallen.lock().unwrap_or_else(PoisonError::into_inner);
    let is_restored: bool =
      read.is_restored() || drawn.as_ref().is_some_and(|drawn| read.latest.is_restored_since(drawn));
    // Teleports are told since the older of the frame drawn before and the previous one: the first where ticks went by
    // undrawn, the second where the same two ticks are drawn again.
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

  /// The pose of `pose`'s object among `poses`, walked by slot: none where its slot holds another object or none.
  fn find_pose<'a>(poses: &mut Peekable<Iter<'a, GamePose>>, pose: &GamePose) -> Option<&'a GamePose> {
    let slot: u32 = pose.id.get_index();

    while poses.next_if(|before| before.id.get_index() < slot).is_some() {}

    poses
      .next_if(|before| before.id.get_index() == slot)
      .filter(|before| before.id == pose.id)
  }

  /// Appends the cycles of each drawn creature that walks as `read`'s latest frame's motion names them, from the tick
  /// each began on. Every rate is nothing while the game is paused.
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

  /// Appends each drawn creature that walks, on its feet, where `latest` stands it, as each one moving keeps a grass
  /// bender; the player bends the grass as the camera.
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
  /// Reads nothing before the first loop frame, else everything from one read of the loop at `now`, so the scene frame
  /// draws one moment of it. Objects stand where the latest tick left them.
  fn read(&self, now: Instant, known: Option<u64>, frame: &mut WorldObjectFrame) -> WorldObjectRead {
    let Some(read): Option<LoopRead<GameFrame>> = self.snapshots.read(now) else {
      return WorldObjectRead::Waiting;
    };

    let entered: u64 = u64::from(read.latest.state.level_entered);

    if self.restores.swap(read.latest.restores, Ordering::AcqRel) != read.latest.restores {
      self.level.store(entered, Ordering::Release);
    }

    // A frame of another level: one entered since, while the view swaps it in, or the one left, for a scene let go.
    if self.level.load(Ordering::Acquire) != entered {
      return WorldObjectRead::Waiting;
    }

    let revision: u64 = self.get_revision(&read.latest);
    let answer: WorldObjectRead = if known == Some(revision) {
      WorldObjectRead::Unchanged
    } else {
      self.append_objects(&read.latest.state, &mut frame.objects);

      WorldObjectRead::Changed { revision }
    };

    self.append_transforms(&read, now, frame);
    self.append_cycles(&read, &mut frame.cycles);
    self.append_grass_benders(&read.latest.state, &mut frame.grass_benders);

    if let Some(hud) = &self.player_hud {
      hud.take_effects(&mut frame.effects);
      hud.append_lights(&read.latest.state, read.drawn_time, &mut frame.lights);
      hud.take_grass_shots(&read.latest.state, &mut frame.grass_shots);
    }

    answer
  }
}
