use std::time::Duration;

use xrf_collections::HashMap;
use xrf_renderer_contract::RenderGrassBender;

use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::level::grass::creature_bender::CreatureBender;
use crate::level::grass::grass_bender_slot::GrassBenderSlot;
use crate::level::grass::grass_view::GrassView;
use crate::level::grass::hosted_grass::HostedGrass;

/// Grass benders of a level besides the camera, kept as the extended engine's `IGame_Persistent` keeps them.
///
/// A creature near the camera and in view tries the slot a ring points at, and is checked again some frames later. A
/// shot takes the first free slot and fades out. The settings' `benders` limits the slots, up to
/// [`RenderGrassBender::LIMIT`]. This is presentation only and never affects the game.
pub(crate) struct LevelGrassBenders {
  slots: [GrassBenderSlot; RenderGrassBender::LIMIT],
  /// Slot the next creature tries (`grass_data::index`).
  ring: usize,
  /// Frames advanced so far, which time the creatures' checks.
  frame: u64,
  creatures: HashMap<u64, CreatureBender>,
}

impl LevelGrassBenders {
  /// Shortest wait between a creature's checks and the random spread added to it, in frames (`Random.randI(10, 35)`).
  const CHECK_WAIT: u64 = 10;
  const CHECK_SPREAD: u64 = 26;

  /// Extra frames before the next check of a creature in view.
  const IN_VIEW_WAIT: u64 = 60;

  pub(crate) fn new() -> Self {
    Self {
      slots: [GrassBenderSlot::default(); RenderGrassBender::LIMIT],
      ring: 0,
      frame: 0,
      creatures: HashMap::new(),
    }
  }

  /// Advances the benders by `step` and returns the slots for the grass draw, up to the last one held.
  ///
  /// Creatures in `hosted` keep or claim slots, creatures no longer in it free theirs, and its shots push the grass.
  pub(crate) fn advance(
    &mut self,
    view: &GrassView<'_>,
    hosted: HostedGrass<'_>,
    step: Duration,
  ) -> Vec<RenderGrassBender> {
    let limit: usize = view.get_limit();

    self.frame += 1;
    self.slots[limit..].fill(GrassBenderSlot::default());
    self.forget_gone(hosted.benders);

    for bender in hosted.benders {
      self.update_creature(bender, view);
    }

    for shot in hosted.shots {
      self.add_shot(shot, view);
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

  /// Frees every slot and forgets every creature.
  pub(crate) fn clear(&mut self) {
    self.slots = [GrassBenderSlot::default(); RenderGrassBender::LIMIT];
    self.ring = 0;
    self.creatures.clear();
  }

  /// Frees the slots of creatures missing from `benders`, as a removed or dead one does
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

  /// Moves a creature's slot along with it, and every few frames checks that the creature is near and in view, as
  /// `IGame_Persistent::GrassBendersUpdate` does.
  ///
  /// One that is not loses its slot; one without a slot tries the ring's.
  fn update_creature(&mut self, bender: &WorldHostGrassBender, view: &GrassView<'_>) {
    let limit: usize = view.get_limit();
    let frame: u64 = self.frame;
    let wait: u64 = Self::get_check_wait(bender.key, frame);
    let creature: &mut CreatureBender = self.creatures.entry(bender.key).or_default();

    // A shot can take a creature's slot; the creature then tries for another later.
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

    if !view.is_near(bender.position) || !view.is_seen(bender.position, radius) {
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

  /// Pushes the grass ahead of a shot near the camera, as `IGame_Persistent::GrassBendersAddShot` does.
  ///
  /// It strengthens the push left by the weapon's last shot, or takes the first free slot.
  fn add_shot(&mut self, shot: &WorldHostGrassShot, view: &GrassView<'_>) {
    let strength: f32 = view.settings.shot_strength;
    let radius: f32 = view.settings.shot_radius;

    if strength <= 0.0 || !view.is_near(shot.position) {
      return;
    }

    let slots: &mut [GrassBenderSlot] = &mut self.slots[..view.get_limit()];

    if let Some(held) = slots.iter_mut().find(|slot| slot.key == Some(shot.key)) {
      *held = GrassBenderSlot {
        time: held.time,
        reach: held.reach,
        strength: held.strength,
        ..GrassBenderSlot::shot(shot, radius, held.target + strength)
      };
    } else if let Some(free) = slots.iter_mut().find(|slot| slot.radius == 0.0) {
      *free = GrassBenderSlot::shot(shot, radius, strength);
    }
  }

  /// Returns the frames until the next check of the creature at `key`, varied by key and `frame` to spread the checks
  /// out.
  fn get_check_wait(key: u64, frame: u64) -> u64 {
    // SplitMix64's finaliser over the key and the frame.
    let mut mixed: u64 = key ^ frame.rotate_left(32);

    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^= mixed >> 31;

    Self::CHECK_WAIT + mixed % Self::CHECK_SPREAD
  }
}
