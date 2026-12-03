use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{
  ObjectId, ObjectLifecycle, ObjectRecord, ObjectRegistry, ObjectTable, StateDigest, StateHasher,
};

use crate::formation::formation_context::FormationContext;
use crate::formation::formation_slot::FormationSlot;
use crate::formation::formation_type::FormationType;
use crate::locomotion::locomotion_config::LocomotionConfig;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::navigation::move_request::MoveRequest;
use crate::navigation::navigation::Navigation;

/// Formation slots, a game loop system and a goal source: each follower of a walking commander asks navigation, once a
/// second or at once without a request, to move it to its slot around where the commander stands, at the commander's
/// speed, or running while far behind. A follower whose commander no longer moves loses its slot and its request.
/// xray16: `xr_patrol` `PatrolManager`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormationSlots {
  slots: ObjectTable<FormationSlot>,
  config: Arc<LocomotionConfig>,
}

impl FormationSlots {
  /// Time between two moves a follower requests to its slot (`xr_patrol`).
  pub const AIM_INTERVAL: Duration = Duration::from_secs(1);

  /// Creates formation slots whose followers run at the speeds of `config`.
  pub fn new(config: Arc<LocomotionConfig>) -> Self {
    Self {
      slots: ObjectTable::default(),
      config,
    }
  }

  /// Returns each follower's slot.
  pub fn get_slots(&self) -> &ObjectTable<FormationSlot> {
    &self.slots
  }

  /// Gives `commander`'s followers new slots of the default formation: each of `followers` that is a living, online,
  /// unheld creature whose section has settings, in order, until the slots run out. The others stand. Followers it had
  /// before are released first, and each new one's move is aborted, so it is sent to its slot at the next step.
  pub fn assign(&mut self, commander: ObjectId, followers: &[ObjectId], context: FormationContext<'_>) {
    let FormationContext { objects, navigation } = context;
    let formation_type: FormationType = FormationType::default();
    let mut index: u8 = 0;

    self.release_followers(commander, navigation);

    for follower in followers.iter().copied() {
      if follower == commander || !self.can_follow(objects, follower) {
        continue;
      }

      if formation_type.get_offset(index).is_none() {
        break;
      }

      navigation.abort_move(follower);
      self.slots.insert(
        follower,
        FormationSlot {
          commander,
          index,
          formation_type,
          time_to_aim: Duration::ZERO,
        },
      );
      index += 1;
    }
  }

  /// Takes `follower`'s slot and aborts its move; `false`, changing nothing, when it has none.
  pub fn release(&mut self, follower: ObjectId, navigation: &mut Navigation) -> bool {
    if self.slots.remove(follower).is_none() {
      return false;
    }

    navigation.abort_move(follower);

    true
  }

  /// Takes the slots of every follower of `commander` and aborts their moves, returning how many there were.
  pub fn release_followers(&mut self, commander: ObjectId, navigation: &mut Navigation) -> usize {
    let mut released: usize = 0;

    self.slots.retain(|follower, slot| {
      if slot.commander != commander {
        return true;
      }

      navigation.abort_move(follower);
      released += 1;

      false
    });

    released
  }

  /// Returns whether `id` may take a slot: a living, online, unheld creature whose section has settings.
  fn can_follow(&self, objects: &ObjectRegistry, id: ObjectId) -> bool {
    objects
      .get_creatures()
      .get(id)
      .is_some_and(|creature| creature.health > 0.0)
      && objects.is_online(id)
      && objects.get_parent(id).is_none()
      && Self::find_settings(&self.config, objects, id).is_some()
  }

  /// Returns the settings in `config` of `id`'s section; `None` without them.
  fn find_settings<'a>(
    config: &'a LocomotionConfig,
    objects: &ObjectRegistry,
    id: ObjectId,
  ) -> Option<&'a LocomotionSettings> {
    objects
      .get_records()
      .get(id)
      .and_then(|record: &ObjectRecord| config.get(&record.section))
  }
}

impl StateDigest for FormationSlots {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      slots,
      // Read once from the configs at the game's start and shared, never written during a game.
      config: _,
    } = self;

    slots.digest(hasher);
  }
}

impl LoopSystem for FormationSlots {
  /// No external commands: the patrol command assigns its slots.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = FormationContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Sends each follower due, in id order, to its slot around where its commander stands, at the commander's speed,
  /// or at its own running speed while farther from the commander than the slot plus its catch-up distance; drops the
  /// slot and request of one whose commander has no move request, as stopped, done walking, offline or released.
  fn step(&mut self, time: &LoopTime, FormationContext { objects, navigation }: FormationContext<'_>) -> XrfResult<()> {
    let Self { slots, config } = self;
    let mut ended: Vec<ObjectId> = Vec::new();

    for (id, slot) in slots.iter_mut() {
      let lead: Option<MoveRequest> = navigation.get_request(slot.commander).copied();
      let (Some(lead), Some(commander), Some(follower), Some(offset)) = (
        lead,
        objects.get_place(slot.commander),
        objects.get_place(id),
        slot.formation_type.get_offset(slot.index),
      ) else {
        ended.push(id);

        continue;
      };

      slot.time_to_aim = slot.time_to_aim.saturating_sub(time.step);

      if navigation.get_request(id).is_some() && !slot.time_to_aim.is_zero() {
        continue;
      }

      let is_far_behind: bool = offset.is_far_behind(follower.position.distance(commander.position));
      let run: Option<f32> = Self::find_settings(config, objects, id).map(|settings| settings.max_run_speed);

      navigation.request_move(
        id,
        MoveRequest {
          goal: offset.get_position(&commander),
          level_vertex: commander.level_vertex.unwrap_or(lead.level_vertex),
          speed: run.filter(|_| is_far_behind).unwrap_or(lead.speed),
          acceptance_radius: MoveRequest::ACCEPTANCE_RADIUS,
        },
      );
      slot.time_to_aim = Self::AIM_INTERVAL;
    }

    for id in ended {
      slots.remove(id);
      navigation.abort_move(id);
    }

    Ok(())
  }

  /// Drops the slots of followers released or taken offline; navigation drops their requests. A follower of a commander
  /// gone offline or released loses its slot at the next step, which finds the commander's request gone.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    self.slots.forget_offline(lifecycle);
    self.slots.forget(lifecycle);
  }
}
