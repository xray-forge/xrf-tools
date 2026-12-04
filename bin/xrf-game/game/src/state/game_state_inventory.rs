use xrf_game_inventory::{InventoryCommand, InventoryRefusal};
use xrf_game_navigation::NavigationLocation;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_vitals::StaminaLoad;
use xrf_math::glam::Vec3;

use crate::state::game_state::GameState;

impl GameState {
  /// How far the player's eye reaches an item it takes, in metres: monolith's pickup ray range and its call-of-duty
  /// pickup's distance (`Actor.cpp`, `Actor_Feel.cpp`).
  pub(crate) const PICKUP_REACH: f32 = 2.0;

  /// How far ahead of the player a dropped item lands, in metres, on the AI map's ground while items have no bodies to
  /// throw (owner's call).
  pub(crate) const DROP_AHEAD: f32 = 0.5;

  /// Applies an inventory `command` to the inventory and registry: the player takes only within reach of its eye, a
  /// drop lands ahead of the player or at a creature's feet, and a given item is stamped with the current tick.
  pub(crate) fn apply_inventory(&mut self, command: InventoryCommand) -> Result<(), InventoryRefusal> {
    let objects: &mut ObjectRegistry = &mut self.progress.objects;

    match command {
      InventoryCommand::Take { owner, item } => {
        let (owner, item) = (Self::find_id(owner)?, Self::find_id(item)?);

        if owner == self.progress.player {
          let position: Vec3 = objects
            .get_records()
            .get(item)
            .ok_or(InventoryRefusal::NoItem)?
            .position;

          if position.distance(self.movement.get_camera().position) > Self::PICKUP_REACH {
            return Err(InventoryRefusal::OutOfReach);
          }
        }

        self.inventory.take(objects, owner, item).map(|_| ())
      }
      InventoryCommand::Move { owner, item, place } => {
        self
          .inventory
          .move_to(objects, (Self::find_id(owner)?, Self::find_id(item)?), place)
      }
      InventoryCommand::Drop { owner, item } => {
        let (owner, item) = (Self::find_id(owner)?, Self::find_id(item)?);
        let place: ObjectPlace = self.find_drop_place(owner)?;

        self
          .inventory
          .drop_item(&mut self.progress.objects, (owner, item), place)
      }
      InventoryCommand::Activate { owner, slot } => self
        .inventory
        .activate(objects, Self::find_id(owner)?, slot)
        .map(|_| ()),
      InventoryCommand::Give { owner, section } => self
        .inventory
        .give(
          objects,
          (Self::find_id(owner)?, &section),
          self.progress.time.get_tick(),
        )
        .map(|_| ()),
    }
  }

  /// Where an item `owner` drops lands: on the AI map's ground half a metre ahead of the player's view, or at a
  /// creature's feet, keeping the owner's level and vertices where the ground is off the map.
  fn find_drop_place(&self, owner: ObjectId) -> Result<ObjectPlace, InventoryRefusal> {
    let standing: ObjectPlace = self
      .progress
      .objects
      .get_place(owner)
      .ok_or(InventoryRefusal::NoOwner)?;
    let ahead: Vec3 = if owner == self.progress.player {
      let forward: Vec3 = self.movement.get_camera().get_forward() * Vec3::new(1.0, 0.0, 1.0);

      standing.position + forward.normalize_or_zero() * Self::DROP_AHEAD
    } else {
      standing.position
    };
    let ground: Option<NavigationLocation> = self
      .level
      .navigation_grid
      .as_ref()
      .and_then(|grid| grid.project_point(ahead, standing.level_vertex));

    Ok(match ground {
      Some(ground) => ObjectPlace {
        position: ground.position,
        level_vertex: Some(ground.level_vertex),
        ..standing
      },
      None => ObjectPlace {
        position: ahead,
        ..standing
      },
    })
  }

  /// Returns what the player carries by its inventory, which stamina weighs before the player moves.
  pub(crate) fn get_player_load(&self) -> StaminaLoad {
    let (objects, player): (&ObjectRegistry, ObjectId) = (&self.progress.objects, self.progress.player);

    StaminaLoad {
      carried: self.inventory.get_weight(objects, player),
      max_carry: self.inventory.get_max_weight(objects, player),
      extra: self.inventory.get_extra_weight(objects, player),
    }
  }

  fn find_id(raw: u64) -> Result<ObjectId, InventoryRefusal> {
    ObjectId::of_raw(raw).ok_or(InventoryRefusal::NoItem)
  }
}
