use std::collections::HashMap;
use std::time::Duration;

use xrf_math::glam::{Vec2, Vec3Swizzles};
use xrf_renderer::{CameraFrame, RenderGrassBender, RenderGrassBendingSettings};

use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::level::grass::creature_bender::CreatureBender;
use crate::level::grass::grass_bender_slot::GrassBenderSlot;
use crate::level::grass::view_cone::ViewCone;

/// The level's grass benders besides the camera, as monolith's `IGame_Persistent` keeps them: the creatures moving
/// through the grass near the camera and in view, each claiming the slot a ring points at and checked again some
/// frames later, and the shots, each taking the first free slot and fading out. As many slots bend as the settings'
/// `benders`; each keeps its bender from frame to frame, so the grass draw measures a bent tuft's motion against the
/// same bender. Presentation only: nothing of it reaches the game.
pub(crate) struct LevelGrassBenders {
  slots: [GrassBenderSlot; Self::SLOTS],
  /// The slot the next creature tries (`grass_data::index`).
  ring: usize,
  /// Frames advanced, which creatures' checks are timed by.
  frame: u64,
  creatures: HashMap<u64, CreatureBender>,
}

impl LevelGrassBenders {
  /// The shader's sixteen slots less the camera's.
  const SLOTS: usize = 15;

  /// Frames a creature waits before its next check, at least and spread over (`Random.randI(10, 35)`).
  const CHECK_WAIT: u64 = 10;
  const CHECK_SPREAD: u64 = 26;

  /// Frames more a creature in view waits before its next check.
  const IN_VIEW_WAIT: u64 = 60;

  pub(crate) fn new() -> Self {
    Self {
      slots: [GrassBenderSlot::default(); Self::SLOTS],
      ring: 0,
      frame: 0,
      creatures: HashMap::new(),
    }
  }

  /// Moves the benders on by a frame `step` long, seen through `camera`, as `settings` bends: the creatures `benders`
  /// names are kept or claim slots, those it no longer names free theirs, and `shots` push the grass. Returns the slots
  /// as the grass draw bends by them, up to the last one held.
  pub(crate) fn advance(
    &mut self,
    (settings, camera, step): (&RenderGrassBendingSettings, &CameraFrame, Duration),
    (benders, shots): (&[WorldHostGrassBender], &[WorldHostGrassShot]),
  ) -> Vec<RenderGrassBender> {
    if !settings.is_enabled {
      self.clear();

      return Vec::new();
    }

    let limit: usize = (settings.benders as usize).clamp(1, Self::SLOTS);
    let view: ViewCone = ViewCone::of(camera);
    let eye: Vec2 = camera.position.xz();

    self.frame += 1;
    self.slots[limit..].fill(GrassBenderSlot::default());
    self.forget_gone(benders);

    for bender in benders {
      self.update_creature(bender, (settings, eye, &view), limit);
    }

    for shot in shots {
      self.add_shot(shot, (settings, eye), limit);
    }

    let seconds: f32 = step.as_secs_f32();

    for slot in &mut self.slots[..limit] {
      slot.animate(seconds);
    }

    let held: usize = self.slots[..limit]
      .iter()
      .rposition(|slot| slot.key.is_some())
      .map_or(0, |last| last + 1);

    self.slots[..held]
      .iter()
      .copied()
      .map(GrassBenderSlot::to_render_bender)
      .collect()
  }

  /// Frees every slot and forgets every creature, as the grass stops bending.
  fn clear(&mut self) {
    self.slots = [GrassBenderSlot::default(); Self::SLOTS];
    self.ring = 0;
    self.creatures.clear();
  }

  /// Frees the slots of the creatures `benders` no longer names, as one gone or dead lets its bender go
  /// (`CPHMovementControl::DestroyCharacter`).
  fn forget_gone(&mut self, benders: &[WorldHostGrassBender]) {
    let Self { slots, creatures, .. } = self;

    creatures.retain(|key, creature| {
      let is_named: bool = benders.iter().any(|bender| bender.key == *key);

      if !is_named && let Some(slot) = creature.slot.filter(|slot| slots[*slot].key == Some(*key)) {
        slots[slot] = GrassBenderSlot::default();
      }

      is_named
    });
  }

  /// Keeps a creature's slot where it stands, and every few frames checks it is near and in view, freeing its slot when
  /// not and claiming the ring's when it holds none, as `IGame_Persistent::GrassBendersUpdate` does.
  fn update_creature(
    &mut self,
    bender: &WorldHostGrassBender,
    (settings, eye, view): (&RenderGrassBendingSettings, Vec2, &ViewCone),
    limit: usize,
  ) {
    let frame: u64 = self.frame;
    let wait: u64 = Self::get_check_wait(bender.key, frame);
    let creature: &mut CreatureBender = self.creatures.entry(bender.key).or_default();

    // A shot can take a creature's slot: it tries for another later.
    if let Some(slot) = creature.slot {
      if slot < limit && self.slots[slot].key == Some(bender.key) {
        self.slots[slot].position = bender.position;
      } else {
        creature.slot = None;
        creature.next_check = frame + wait;
      }
    }

    if frame < creature.next_check {
      return;
    }

    creature.next_check = frame + wait;

    let radius: f32 = creature
      .slot
      .map_or(1.0, |slot| (self.slots[slot].reach + 0.5).max(1.0));
    let is_near: bool = bender.position.xz().distance_squared(eye) <= settings.distance * settings.distance;

    if !is_near || !view.reaches((bender.position, radius)) {
      if let Some(slot) = creature.slot.take() {
        self.slots[slot] = GrassBenderSlot::default();
      }

      return;
    }

    match creature.slot {
      Some(_) => creature.next_check += Self::IN_VIEW_WAIT,
      None => {
        let slot: usize = self.ring % limit;

        if self.slots[slot].key.is_none() {
          self.slots[slot] = GrassBenderSlot::creature(bender.key, bender.position);
          creature.slot = Some(slot);
        }

        self.ring = (slot + 1) % limit;
      }
    }
  }

  /// Pushes the grass ahead of a shot near the camera, strengthening the push its weapon's last shot left or taking the
  /// first free slot, as `IGame_Persistent::GrassBendersAddShot` does.
  fn add_shot(
    &mut self,
    shot: &WorldHostGrassShot,
    (settings, eye): (&RenderGrassBendingSettings, Vec2),
    limit: usize,
  ) {
    let strength: f32 = settings.shot_strength;

    if strength <= 0.0 || shot.position.xz().distance_squared(eye) > settings.distance * settings.distance {
      return;
    }

    let slots: &mut [GrassBenderSlot] = &mut self.slots[..limit];

    if let Some(held) = slots.iter_mut().find(|slot| slot.key == Some(shot.key)) {
      let target: f32 = held.target + strength;

      *held = GrassBenderSlot {
        time: held.time,
        reach: held.reach,
        ..GrassBenderSlot::shot(
          shot.key,
          (shot.position, shot.direction),
          (settings.shot_radius, held.strength, target),
        )
      };
    } else if let Some(free) = slots.iter_mut().find(|slot| slot.radius == 0.0) {
      *free = GrassBenderSlot::shot(
        shot.key,
        (shot.position, shot.direction),
        (settings.shot_radius, 0.001, strength),
      );
    }
  }

  /// Frames the creature at `key` waits from `frame` before its next check, spread by both so checks fall apart.
  fn get_check_wait(key: u64, frame: u64) -> u64 {
    // SplitMix64's finaliser over the key and frame.
    let mut mixed: u64 = key ^ frame.rotate_left(32);

    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^= mixed >> 31;

    Self::CHECK_WAIT + mixed % Self::CHECK_SPREAD
  }
}
