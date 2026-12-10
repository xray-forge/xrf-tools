use std::borrow::Cow;
use std::iter::Peekable;
use std::slice::Iter;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use xrf_game_animation::CreatureMotion;
use xrf_game_loop::{LoopBlend, LoopFrame, LoopRead, LoopSnapshots};
use xrf_math::Vector3d;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::EngineSpace;
use xrf_visual::VisualTransform;
use xrf_world::{
  WorldHostCycle, WorldHostGrassBender, WorldHostObject, WorldHostTransform, WorldObjectFrame, WorldObjectKey,
  WorldObjectMobility, WorldObjectProvider, WorldObjectRead,
};

use crate::state::game_frame::GameFrame;
use crate::state::game_pose::GamePose;
use crate::visual::game_creature_cycles::GameCreatureCycles;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;

/// World provider of online A-Life objects from the loop frames: each unheld object with an object visual, keyed by id
/// and picked by slot, a creature created or dressed in play drawn in the visual it is hit in; the player, seen in
/// first person, is not. Its revision hashes what stands and how, and where static objects stand, once per tick, so the
/// world merges only when objects switch, are created, change dress, a static one moves, or one is picked up or
/// dropped. Movable objects are drawn between the two latest ticks, as the actor view is, and a creature that walks
/// plays the cycle the loop chose for it, held still while the game is paused. Given a player hud, the hands and the
/// firearm drawn stand in first person over them, the weapon section counted in the revision, with what its shots leave
/// at the muzzle. Living creatures that walk and the player's shots bend the grass. None of it reaches game state.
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

  /// Returns the revision at `latest`'s tick, computed once per tick and stable while nothing that stands changes or a
  /// static object moves.
  fn get_revision(&self, latest: &LoopFrame<GameFrame>) -> u64 {
    if self.seen_tick.load(Ordering::Relaxed) == latest.tick {
      return self.seen_revision.load(Ordering::Relaxed);
    }

    let revision: u64 = latest.state.poses.iter().fold(Self::HASH_START, |hash, pose| {
      let Some(object_visual) = self.object_visuals.get_drawn(pose, latest.state.player) else {
        return hash;
      };
      let hash: u64 = Self::hash_visual(hash, pose, &object_visual);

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

  /// Returns `hash` folded with what stands for `pose`: its id, visual, posing cycle, group, mobility and whether it
  /// walks.
  fn hash_visual(hash: u64, pose: &GamePose, object_visual: &GameObjectVisual) -> u64 {
    let hash: u64 = Self::hash_words(
      hash,
      [
        pose.id.get_raw(),
        u64::from(object_visual.group.map_or(0, |group| group.get_index())),
        u64::from(object_visual.mobility == WorldObjectMobility::Movable),
        u64::from(pose.motion.is_some()),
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
      let object_visual: Cow<'_, GameObjectVisual> = self.object_visuals.get_drawn(pose, latest.player)?;

      Some(WorldHostObject {
        key: WorldObjectKey::new(pose.id.get_raw()),
        pick: pose.id.get_index(),
        visual: Arc::clone(&object_visual.visual),
        pose: object_visual.pose.clone(),
        is_animated: pose.motion.is_some(),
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

  /// Appends each drawn movable object's transform as `read` draws it at `now`, in one walk over both frames' poses:
  /// blended a tick behind by the frames' factor, or the latest pose while the loop stands still. One teleported
  /// between the two frames, or only in the latest, snaps there as a teleport.
  fn append_transforms(&self, (read, now): (&LoopRead<GameFrame>, Instant), transforms: &mut Vec<WorldHostTransform>) {
    let is_paused: bool = read.is_paused;
    let mut previous: Peekable<Iter<'_, GamePose>> = read.previous.state.poses.iter().peekable();

    for pose in &read.latest.state.poses {
      if self
        .object_visuals
        .get_drawn(pose, read.latest.state.player)
        .is_none_or(|object_visual| object_visual.mobility != WorldObjectMobility::Movable)
      {
        continue;
      }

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
        transform: Self::get_transform(&drawn),
        is_teleport,
      });
    }

    if let Some(hud) = &self.player_hud {
      hud.append_transforms((&read.latest.state, now, is_paused), transforms);
    }
  }

  /// Appends the cycles of each drawn creature that walks as `read`'s latest frame's motion names them, from the tick
  /// each began on. Every rate is nothing while the game is paused.
  fn append_cycles(&self, read: &LoopRead<GameFrame>, cycles: &mut Vec<WorldHostCycle>) {
    let is_paused: bool = read.is_paused;

    for pose in &read.latest.state.poses {
      let Some(motion): Option<&CreatureMotion> = pose
        .motion
        .as_ref()
        .filter(|_| self.object_visuals.get_drawn(pose, read.latest.state.player).is_some())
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

  /// Appends each drawn creature that walks and has not died where `latest` stands it, as each one moving keeps a grass
  /// bender; the player bends the grass as the camera.
  fn append_grass_benders(&self, latest: &GameFrame, benders: &mut Vec<WorldHostGrassBender>) {
    benders.extend(
      latest
        .poses
        .iter()
        .filter(|pose| pose.motion.as_ref().is_some_and(|motion| !motion.cycle.is_death()))
        .filter(|pose| self.object_visuals.get_drawn(pose, latest.player).is_some())
        .map(|pose| WorldHostGrassBender {
          key: pose.id.get_raw(),
          position: EngineSpace::mirror(pose.position),
        }),
    );
  }
}

impl WorldObjectProvider for GameObjectProvider {
  /// Reads nothing before the first loop frame; else everything from one read of the loop at `now`, so the scene frame
  /// draws one moment of it. Objects stand where the latest tick left them.
  fn read(&self, now: Instant, known: Option<u64>, frame: &mut WorldObjectFrame) -> WorldObjectRead {
    let Some(read): Option<LoopRead<GameFrame>> = self.snapshots.read(now) else {
      return WorldObjectRead::Waiting;
    };
    let revision: u64 = self.get_revision(&read.latest);
    let answer: WorldObjectRead = if known == Some(revision) {
      WorldObjectRead::Unchanged
    } else {
      self.append_objects(&read.latest.state, &mut frame.objects);

      WorldObjectRead::Changed { revision }
    };

    self.append_transforms((&read, now), &mut frame.transforms);
    self.append_cycles(&read, &mut frame.cycles);
    self.append_grass_benders(&read.latest.state, &mut frame.grass_benders);

    if let Some(hud) = &self.player_hud {
      hud.take_effects(&mut frame.effects);
      hud.append_lights((&read.latest.state, read.drawn_time), &mut frame.lights);
      hud.take_grass_shots(&read.latest.state, &mut frame.grass_shots);
    }

    answer
  }
}
