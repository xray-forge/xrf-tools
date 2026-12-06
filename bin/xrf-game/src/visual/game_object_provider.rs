use std::iter::Peekable;
use std::slice::Iter;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use xrf_game_animation::CreatureMotion;
use xrf_game_loop::{LoopBlend, LoopFrame, LoopRead, LoopSnapshots};
use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer::EngineSpace;
use xrf_visual::VisualTransform;
use xrf_world::{
  WorldHostCycle, WorldHostEffect, WorldHostGrassBender, WorldHostGrassShot, WorldHostLight, WorldHostObject,
  WorldHostTransform, WorldObjectKey, WorldObjectMobility, WorldObjectProvider, WorldObjectRead,
};

use crate::state::game_frame::GameFrame;
use crate::state::game_pose::GamePose;
use crate::visual::game_creature_cycles::GameCreatureCycles;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;

/// World provider of online A-Life objects from the loop frames: each unheld object with an object visual, keyed by id
/// and picked by slot. Its revision hashes what stands and how, and where static objects stand, once per tick, so the
/// world merges only when objects switch, a static one moves, or one is picked up or dropped. Movable objects are drawn
/// between the two latest ticks, as the actor view is, and a creature that walks plays the cycle the loop chose for it,
/// held still while the game is paused. Given a player hud, the hands and the firearm drawn stand in
/// first person over them, the weapon section counted in the revision, with what its shots leave at the muzzle. Living
/// creatures that walk and the player's shots bend the grass. None of it reaches game state.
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
}

impl GameObjectProvider {
  /// FNV-1a 64-bit offset basis and prime.
  const HASH_START: u64 = 0xcbf2_9ce4_8422_2325;
  const HASH_PRIME: u64 = 0x0000_0100_0000_01b3;

  /// Creates a provider of online objects from `snapshots`, drawn as `object_visuals` says.
  pub(crate) fn new(snapshots: Arc<LoopSnapshots<GameFrame>>, object_visuals: Arc<GameObjectVisuals>) -> Self {
    Self {
      snapshots,
      object_visuals,
      cycles: GameCreatureCycles::new(),
      player_hud: None,
      seen_tick: AtomicU64::new(u64::MAX),
      seen_revision: AtomicU64::new(0),
    }
  }

  /// The same provider drawing the player's first-person hands and weapon as `player_hud` places them.
  pub(crate) fn with_player_hud(self, player_hud: Arc<GamePlayerHud>) -> Self {
    Self {
      player_hud: Some(player_hud),
      ..self
    }
  }

  /// Returns the object visual `pose` is drawn with; `None` when held or drawn as nothing.
  fn get_drawn_look(&self, pose: &GamePose) -> Option<&GameObjectVisual> {
    if pose.holder.is_some() {
      return None;
    }

    self.object_visuals.get(pose.id)
  }

  /// Returns the revision at `latest`'s tick, computed once per tick and stable while nothing that stands changes or a
  /// static object moves.
  fn get_revision(&self, latest: &LoopFrame<GameFrame>) -> u64 {
    if self.seen_tick.load(Ordering::Relaxed) == latest.tick {
      return self.seen_revision.load(Ordering::Relaxed);
    }

    let revision: u64 = latest.state.poses.iter().fold(Self::HASH_START, |hash, pose| {
      let Some(object_visual) = self.get_drawn_look(pose) else {
        return hash;
      };
      let hash: u64 = Self::hash_visual(hash, pose, object_visual);

      if object_visual.mobility == WorldObjectMobility::Movable {
        return hash;
      }

      Self::hash_words(
        hash,
        [
          pose.position.x,
          pose.position.y,
          pose.position.z,
          pose.direction.x,
          pose.direction.y,
          pose.direction.z,
        ]
        .map(|value| u64::from(value.to_bits())),
      )
    });
    let drawn: Option<&str> = self
      .player_hud
      .as_ref()
      .and_then(|hud| hud.find_drawn(&latest.state))
      .map(|(hand, _, _)| hand.section.as_str());
    let revision: u64 = drawn.map_or(revision, |section| Self::hash_text(revision, section));

    self.seen_revision.store(revision, Ordering::Relaxed);
    self.seen_tick.store(latest.tick, Ordering::Relaxed);

    revision
  }

  /// Returns `hash` folded with what stands for `pose`: its id, visual, posing cycle, group and mobility.
  fn hash_visual(hash: u64, pose: &GamePose, object_visual: &GameObjectVisual) -> u64 {
    let hash: u64 = Self::hash_words(
      hash,
      [
        pose.id.get_raw(),
        u64::from(object_visual.group.map_or(0, |group| group.get_index())),
        u64::from(object_visual.mobility == WorldObjectMobility::Movable),
        u64::from(object_visual.is_walked),
      ],
    );
    let hash: u64 = Self::hash_text(hash, &object_visual.visual);

    Self::hash_text(hash, object_visual.pose.as_deref().unwrap_or_default())
  }

  /// Returns `hash` folded with `text`'s length and bytes.
  fn hash_text(hash: u64, text: &str) -> u64 {
    let hash: u64 = Self::hash_words(hash, [text.len() as u64]);

    Self::hash_words(hash, text.bytes().map(u64::from))
  }

  /// Returns `hash` folded with each of `words`.
  fn hash_words(hash: u64, words: impl IntoIterator<Item = u64>) -> u64 {
    words
      .into_iter()
      .fold(hash, |hash, word| (hash ^ word).wrapping_mul(Self::HASH_PRIME))
  }

  /// Returns the display transform from `pose` and `object_visual`'s offset, left out while navigation moves it:
  /// `CGameObject::net_Spawn`'s `XFORM` in renderer space.
  fn get_transform(pose: &GamePose, object_visual: &GameObjectVisual) -> Mat4 {
    let offset: Vec3 = if pose.is_navigating {
      Vec3::ZERO
    } else {
      object_visual.offset
    };

    Mat4::from_cols_array(
      &VisualTransform::of_spawn(&Vector3d::from(pose.position + offset), &Vector3d::from(pose.direction)).to_matrix(),
    )
  }
}

impl WorldObjectProvider for GameObjectProvider {
  /// Reads nothing before the first loop frame. Objects stand where the latest tick left them.
  fn read(&self, _: Instant, known: Option<u64>, objects: &mut Vec<WorldHostObject>) -> WorldObjectRead {
    let Some(latest) = self.snapshots.get_latest() else {
      return WorldObjectRead::Waiting;
    };
    let revision: u64 = self.get_revision(&latest);

    if known == Some(revision) {
      return WorldObjectRead::Unchanged;
    }

    objects.extend(latest.state.poses.iter().filter_map(|pose| {
      let object_visual: &GameObjectVisual = self.get_drawn_look(pose)?;

      Some(WorldHostObject {
        key: WorldObjectKey::new(pose.id.get_raw()),
        pick: pose.id.get_index(),
        visual: Arc::clone(&object_visual.visual),
        pose: object_visual.pose.clone(),
        is_animated: object_visual.is_walked,
        transform: Self::get_transform(pose, object_visual),
        attachment: None,
        bone_visibility: Vec::new(),
        group: object_visual.group,
        mobility: object_visual.mobility,
      })
    }));

    if let Some(hud) = &self.player_hud {
      hud.append_objects(&latest.state, objects);
    }

    // The poses are in id order, slot first; the world takes keys ascending by their raw value, generation first.
    objects.sort_unstable_by_key(|object| object.key);

    WorldObjectRead::Changed { revision }
  }

  /// Appends each drawn movable object's transform at `now` in one walk over both frames' poses: blended a tick behind
  /// by the frames' factor, or the latest pose while the loop stands still. One teleported between the two frames, or
  /// only in the latest, snaps there as a teleport.
  fn read_transforms(&self, now: Instant, transforms: &mut Vec<WorldHostTransform>) {
    let Some(read): Option<LoopRead<GameFrame>> = self.snapshots.read(now) else {
      return;
    };
    let is_paused: bool = self.snapshots.is_paused();
    let mut previous: Peekable<Iter<'_, GamePose>> = read.previous.state.poses.iter().peekable();

    for pose in &read.latest.state.poses {
      let Some(object_visual) = self
        .get_drawn_look(pose)
        .filter(|object_visual| object_visual.mobility == WorldObjectMobility::Movable)
      else {
        continue;
      };
      let slot: u32 = pose.id.get_index();

      while previous.next_if(|before| before.id.get_index() < slot).is_some() {}

      // A slot taken by another object since the previous frame holds no earlier pose of this one.
      let before: Option<&GamePose> = previous
        .next_if(|before| before.id.get_index() == slot)
        .filter(|before| before.id == pose.id);
      let is_teleport: bool = before.is_none_or(|before| !pose.is_moved_on_from(before));
      let drawn: GamePose = match before {
        Some(before) if !is_teleport && !is_paused => before.blend(pose, read.alpha),
        _ => pose.clone(),
      };

      transforms.push(WorldHostTransform {
        key: WorldObjectKey::new(pose.id.get_raw()),
        transform: Self::get_transform(&drawn, object_visual),
        is_teleport,
      });
    }

    if let Some(hud) = &self.player_hud {
      hud.append_transforms((&read.latest.state, now, is_paused), transforms);
    }
  }

  /// Appends the cycles of each drawn creature that walks as the latest frame's motion names them, from the tick each
  /// began on. Every rate is nothing while the game is paused.
  fn read_cycles(&self, now: Instant, cycles: &mut Vec<WorldHostCycle>) {
    let Some(read): Option<LoopRead<GameFrame>> = self.snapshots.read(now) else {
      return;
    };
    let is_paused: bool = self.snapshots.is_paused();

    for pose in &read.latest.state.poses {
      let Some(motion): Option<&CreatureMotion> = pose
        .motion
        .as_ref()
        .filter(|_| self.get_drawn_look(pose).is_some_and(|look| look.is_walked))
      else {
        continue;
      };

      self
        .cycles
        .append(WorldObjectKey::new(pose.id.get_raw()), (motion, is_paused), cycles);
    }

    if let Some(hud) = &self.player_hud {
      hud.append_cycles((&read.latest.state, is_paused), cycles);
    }
  }

  /// Takes the effects the player's shots started at the muzzle.
  fn take_effects(&self, effects: &mut Vec<WorldHostEffect>) {
    if let Some(hud) = &self.player_hud {
      hud.take_effects(effects);
    }
  }

  /// Appends the flash of the player's last shot while it has not faded at the loop's time drawn at `now`, which a
  /// held loop holds.
  fn read_lights(&self, now: Instant, lights: &mut Vec<WorldHostLight>) {
    if let (Some(hud), Some(latest), Some(drawn)) = (
      &self.player_hud,
      self.snapshots.get_latest(),
      self.snapshots.get_drawn_time(now),
    ) {
      hud.append_lights((&latest.state, drawn), lights);
    }
  }

  /// Appends each drawn creature that walks and has not died where the latest frame stands it, as each one moving
  /// keeps a grass bender; the player bends the grass as the camera.
  fn read_grass_benders(&self, now: Instant, benders: &mut Vec<WorldHostGrassBender>) {
    let Some(read): Option<LoopRead<GameFrame>> = self.snapshots.read(now) else {
      return;
    };
    let frame: &GameFrame = &read.latest.state;

    benders.extend(
      frame
        .poses
        .iter()
        .filter(|pose| pose.id != frame.player)
        .filter(|pose| pose.motion.as_ref().is_some_and(|motion| !motion.cycle.is_death()))
        .filter(|pose| self.get_drawn_look(pose).is_some_and(|look| look.is_walked))
        .map(|pose| WorldHostGrassBender {
          key: pose.id.get_raw(),
          position: EngineSpace::mirror(pose.position),
        }),
    );
  }

  /// Takes the player's shots fired since the last take, pushing the grass ahead of the latest frame's eye.
  fn take_grass_shots(&self, shots: &mut Vec<WorldHostGrassShot>) {
    if let (Some(hud), Some(latest)) = (&self.player_hud, self.snapshots.get_latest()) {
      hud.take_grass_shots(&latest.state, shots);
    }
  }
}
