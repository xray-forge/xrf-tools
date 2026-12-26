use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::formation::formation_context::FormationContext;
use crate::formation::formation_slot::FormationSlot;
use crate::formation::formation_type::FormationType;
use crate::goal::move_goal::MoveGoal;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::navigation::navigation_raycast::NavigationRaycast;
use crate::patrol::patrol_route::PatrolRoute;
use crate::state::navigation_stores::NavigationStores;

/// Formation slots, a game loop system and a goal source: each follower of a commander on a route is sent, at once and
/// then once a second, to its slot around where the commander stands, at the commander's speed, or running while far
/// behind. A follower whose commander's route ended loses its slot; one whose commander only halts on it keeps it. It
/// keeps no state: the slots live in the world's navigation stores. xray16: `xr_patrol` `PatrolManager`.
#[derive(Clone, Copy, Debug)]
pub struct FormationSlots;

impl FormationSlots {
  /// Time between two sends of a follower to its slot (`xr_patrol`).
  pub const AIM_INTERVAL: Duration = Duration::from_secs(1);

  /// Sends each follower due, in id order, to its slot around where its commander stands, at the commander's speed,
  /// or at its own running speed while farther from the commander than the slot plus its catch-up distance; drops the
  /// slot of one whose commander has no route, as stopped, done walking, dead, offline or released. A slot is on the
  /// ground of `navigation_grid`; on a level without one there is nowhere to send anyone.
  pub fn step(time: &LoopTime, context: FormationContext<'_>, navigation_grid: Option<&NavigationGrid>) {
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
      let lead: Option<f32> = stores
        .routes
        .get(slot.commander)
        .map(|route: &PatrolRoute| route.goal.speed);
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

      if slot.goal.is_some() && !slot.time_to_aim.is_zero() {
        Self::write_slot(&mut stores.slots, id, slot, tick);

        continue;
      }

      let is_far_behind: bool = offset.is_far_behind(follower.position.distance(commander.position));
      let run: Option<f32> =
        Self::find_settings(&config.locomotion, objects, id).map(|settings| settings.max_run_speed);

      // Over the ground from the commander, so a slot past a wall or a ledge stands this side of it.
      let ground: Option<NavigationLocation> = navigation_grid
        .and_then(|grid| {
          grid.raycast(
            commander.position,
            commander.level_vertex,
            offset.get_position(&commander),
          )
        })
        .map(|walk: NavigationRaycast| walk.location);

      slot.goal = ground.map(|ground| MoveGoal {
        position: ground.position,
        level_vertex: Some(ground.level_vertex),
        speed: run.filter(|_| is_far_behind).unwrap_or(lead),
        acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
        is_stop: true,
      });
      slot.time_to_aim = Self::AIM_INTERVAL;
      Self::write_slot(&mut stores.slots, id, slot, tick);
    }

    for id in ended {
      stores.slots.remove(id);
    }
  }

  /// Gives `commander`'s followers new slots of the default formation at `tick`: each of `followers` that is a living,
  /// online, unheld creature whose section has settings, in order, until the slots run out. The others stand. Followers
  /// it had before are released first, and each new one is sent to its slot at the next step.
  pub fn assign(commander: ObjectId, followers: &[ObjectId], context: FormationContext<'_>, tick: u64) {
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

      stores.slots.insert(
        follower,
        FormationSlot {
          commander,
          index,
          formation_type,
          goal: None,
          time_to_aim: Duration::ZERO,
        },
        tick,
      );
      index += 1;
    }
  }

  /// Takes `follower`'s slot in `stores`; `false`, changing nothing, when it has none.
  pub fn release(stores: &mut NavigationStores, follower: ObjectId) -> bool {
    stores.slots.remove(follower).is_some()
  }

  /// Takes the slots in `stores` of every follower of `commander`, in id order, returning how many there were.
  pub fn release_followers(stores: &mut NavigationStores, commander: ObjectId) -> usize {
    let followers: Vec<ObjectId> = stores
      .slots
      .iter()
      .filter(|(_, slot)| slot.commander == commander)
      .map(|(id, _)| id)
      .collect();

    for follower in followers.iter().copied() {
      stores.slots.remove(follower);
    }

    followers.len()
  }

  /// Writes `slot` as `id`'s at `tick` when it differs from the slot held, so an unchanged row keeps its tick.
  fn write_slot(slots: &mut Store<FormationSlot, Online>, id: ObjectId, slot: FormationSlot, tick: u64) {
    if let Some(mut row) = slots.get_mut(id, tick)
      && *row != slot
    {
      *row = slot;
    }
  }

  /// Returns whether `id` may take a slot: a living, online, unheld creature whose section `locomotion` walks.
  fn can_follow(locomotion: &BTreeMap<String, LocomotionSettings>, objects: &ObjectRegistry, id: ObjectId) -> bool {
    objects.is_alive(id)
      && objects.is_online(id)
      && objects.get_parent(id).is_none()
      && Self::find_settings(locomotion, objects, id).is_some()
  }

  /// Returns the settings `locomotion` has of `id`'s section; `None` without them.
  fn find_settings<'a>(
    locomotion: &'a BTreeMap<String, LocomotionSettings>,
    objects: &ObjectRegistry,
    id: ObjectId,
  ) -> Option<&'a LocomotionSettings> {
    objects
      .get_records()
      .get(id)
      .and_then(|record: &ObjectRecord| locomotion.get(&record.section))
  }
}
