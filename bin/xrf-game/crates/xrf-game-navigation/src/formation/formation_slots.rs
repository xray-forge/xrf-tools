use std::time::Duration;

use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::formation::formation_context::FormationContext;
use crate::formation::formation_slot::FormationSlot;
use crate::formation::formation_type::FormationType;
use crate::locomotion::locomotion_config::LocomotionConfig;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::navigation::move_request::MoveRequest;
use crate::state::navigation_stores::NavigationStores;

/// Formation slots, a game loop system and a goal source: each follower of a walking commander asks navigation, once a
/// second or at once without a request, to move it to its slot around where the commander stands, at the commander's
/// speed, or running while far behind. A follower whose commander no longer moves loses its slot and its request. It
/// keeps no state: the slots live in the world's navigation stores. xray16: `xr_patrol` `PatrolManager`.
#[derive(Clone, Copy, Debug)]
pub struct FormationSlots;

impl FormationSlots {
  /// Time between two moves a follower requests to its slot (`xr_patrol`).
  pub const AIM_INTERVAL: Duration = Duration::from_secs(1);

  /// Sends each follower due, in id order, to its slot around where its commander stands, at the commander's speed,
  /// or at its own running speed while farther from the commander than the slot plus its catch-up distance; drops the
  /// slot and request of one whose commander has no move request, as stopped, done walking, offline or released.
  pub fn step(time: &LoopTime, context: FormationContext<'_>) {
    let FormationContext {
      config,
      stores,
      objects,
    } = context;
    let tick: u64 = time.tick;
    let followers: Vec<ObjectId> = stores.slots.iter().map(|(id, _)| id).collect();
    let mut ended: Vec<ObjectId> = Vec::new();

    for id in followers {
      let Some(mut slot) = stores.slots.get(id).copied() else {
        continue;
      };
      let lead: Option<MoveRequest> = stores.requests.get(slot.commander).copied();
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

      if stores.requests.contains(id) && !slot.time_to_aim.is_zero() {
        Self::write_slot(&mut stores.slots, (id, slot), tick);

        continue;
      }

      let is_far_behind: bool = offset.is_far_behind(follower.position.distance(commander.position));
      let run: Option<f32> =
        Self::find_settings(&config.locomotion, objects, id).map(|settings| settings.max_run_speed);

      stores.request_move(
        id,
        MoveRequest {
          goal: offset.get_position(&commander),
          level_vertex: commander.level_vertex.unwrap_or(lead.level_vertex),
          speed: run.filter(|_| is_far_behind).unwrap_or(lead.speed),
          acceptance_radius: MoveRequest::ACCEPTANCE_RADIUS,
        },
        tick,
      );
      slot.time_to_aim = Self::AIM_INTERVAL;
      Self::write_slot(&mut stores.slots, (id, slot), tick);
    }

    for id in ended {
      stores.slots.remove(id);
      stores.abort_move(id);
    }
  }

  /// Gives `commander`'s followers new slots of the default formation at `tick`: each of `followers` that is a living,
  /// online, unheld creature whose section has settings, in order, until the slots run out. The others stand. Followers
  /// it had before are released first, and each new one's move is aborted, so it is sent to its slot at the next step.
  pub fn assign((commander, followers): (ObjectId, &[ObjectId]), context: FormationContext<'_>, tick: u64) {
    let FormationContext {
      config,
      stores,
      objects,
    } = context;
    let formation_type: FormationType = FormationType::default();
    let mut index: u8 = 0;

    Self::release_followers(stores, commander);

    for follower in followers.iter().copied() {
      if follower == commander || !Self::can_follow(&config.locomotion, objects, follower) {
        continue;
      }

      if formation_type.get_offset(index).is_none() {
        break;
      }

      stores.abort_move(follower);
      stores.slots.insert(
        follower,
        FormationSlot {
          commander,
          index,
          formation_type,
          time_to_aim: Duration::ZERO,
        },
        tick,
      );
      index += 1;
    }
  }

  /// Takes `follower`'s slot in `stores` and aborts its move; `false`, changing nothing, when it has none.
  pub fn release(stores: &mut NavigationStores, follower: ObjectId) -> bool {
    if stores.slots.remove(follower).is_none() {
      return false;
    }

    stores.abort_move(follower);

    true
  }

  /// Takes the slots in `stores` of every follower of `commander`, in id order, and aborts their moves, returning how
  /// many there were.
  pub fn release_followers(stores: &mut NavigationStores, commander: ObjectId) -> usize {
    let followers: Vec<ObjectId> = stores
      .slots
      .iter()
      .filter(|(_, slot)| slot.commander == commander)
      .map(|(id, _)| id)
      .collect();

    for follower in followers.iter().copied() {
      stores.slots.remove(follower);
      stores.abort_move(follower);
    }

    followers.len()
  }

  /// Writes `slot` as `id`'s at `tick` when it differs from the slot held, so an unchanged row keeps its tick.
  fn write_slot(slots: &mut Store<FormationSlot, Online>, (id, slot): (ObjectId, FormationSlot), tick: u64) {
    if let Some(mut row) = slots.get_mut(id, tick)
      && *row != slot
    {
      *row = slot;
    }
  }

  /// Returns whether `id` may take a slot: a living, online, unheld creature whose section has settings in `config`.
  fn can_follow(config: &LocomotionConfig, objects: &ObjectRegistry, id: ObjectId) -> bool {
    objects
      .get_creatures()
      .get(id)
      .is_some_and(|creature| creature.health > 0.0)
      && objects.is_online(id)
      && objects.get_parent(id).is_none()
      && Self::find_settings(config, objects, id).is_some()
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
