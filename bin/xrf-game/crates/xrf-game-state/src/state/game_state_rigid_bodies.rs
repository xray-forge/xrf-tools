use xrf_error::XrfResult;
use xrf_game_collision::{RigidBodies, RigidBodiesContext, RigidBody, RigidBodyToss};
use xrf_game_loop::LoopTime;
use xrf_game_movement::Mover;
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry, ObjectTransfer, TeleportCause};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::state::game_state::GameState;

impl GameState {
  /// Speed in m/s, forward and up, that an item leaves the hand with, beside the speed of who drops it. On level ground
  /// it comes to rest within reach.
  const TOSS_SPEED: (f32, f32) = (0.6, 0.5);

  /// Most spin about each axis, in radians a second, that an item leaves the hand with. A drop lasts half a second, so
  /// two items let go in one spot land turned well apart.
  const TOSS_SPIN: f32 = 6.0;

  /// Least mass in kilograms of a falling item, as some items weigh nothing.
  const LEAST_ITEM_MASS: f32 = 0.05;

  const TOSS_DOMAIN: u64 = RandomAddress::domain("collision.toss");

  /// Returns the motion of object `id` while it falls; `None` for one at rest or held.
  pub fn find_rigid_body(&self, id: ObjectId) -> Option<&RigidBody> {
    self.world.stores.rigid_bodies.get(id)
  }

  /// Moves the loose items that fall through the tick of `time`.
  pub(crate) fn step_rigid_bodies(&mut self, time: &LoopTime) -> XrfResult<()> {
    if self.world.stores.rigid_bodies.is_empty() {
      return Ok(());
    }

    let pool = self.pool.clone();

    self.run_rigid_bodies(*time, |context| match &pool {
      Some(pool) => pool.install(|| RigidBodies::step(context)),
      None => RigidBodies::step(context),
    })
  }

  /// Starts the falls of the items that `lifecycle` tells were dropped. A taken one falls no more, and what touched it
  /// may fall. One dropped offline, where no level can stop it, is laid at the feet of who dropped it.
  pub(crate) fn drop_items(&mut self, lifecycle: &ObjectLifecycle) {
    for transfer in lifecycle.get_transfers() {
      let ObjectTransfer { object, from, to, .. } = transfer;
      let objects: &ObjectRegistry = &self.world.objects;
      let time: LoopTime = self.progress.time.get_loop_time();

      if !objects.get_items().contains(*object) {
        continue;
      }

      if objects.get_parent(*object).is_some() {
        // Not one just made for its holder, nor one inside a taken bag: neither lay on the level.
        let was_loose: bool = from.is_none()
          && objects.is_online(*object)
          && objects.get_parent(*object) == *to
          && !lifecycle.get_created().contains(object);

        self.run_rigid_bodies(time, |context| {
          RigidBodies::hold(context, *object);

          if was_loose {
            RigidBodies::wake_touching(context, *object);
          }
        });
      } else if !objects.is_online(*object) {
        if let Some(feet) = from.and_then(|owner| objects.get_place(owner)) {
          self.world.objects.teleport_to(*object, feet, TeleportCause::Drop);
        }
      } else if !self.world.stores.projectiles.contains(*object) {
        let toss: RigidBodyToss = self.find_toss(*object, *from, time.tick);

        self.run_rigid_bodies(time, |context| RigidBodies::drop(context, *object, toss));
      }
    }
  }

  /// Returns the way `item` leaves the hand of `owner` at `tick`: a little ahead and up, turning at random. Without an
  /// owner, as out of a bag that is gone, it only turns.
  fn find_toss(&mut self, item: ObjectId, owner: Option<ObjectId>, tick: u64) -> RigidBodyToss {
    let mut random: RandomStream = self.world.random.next(Self::TOSS_DOMAIN, item, tick);
    let spin: Vec3 = Vec3::from_array(std::array::from_fn(|_| {
      (random.next_f32() * 2.0 - 1.0) * Self::TOSS_SPIN
    }));
    let objects: &ObjectRegistry = &self.world.objects;
    let Some(standing) = owner.and_then(|owner| objects.get_place(owner)) else {
      return RigidBodyToss {
        velocity: Vec3::ZERO,
        spin,
        origin: objects.get_place(item).map_or(Vec3::ZERO, |place| place.position),
      };
    };
    let forward: Vec3 = owner
      .and_then(|owner| self.world.stores.character_bodies.get(owner))
      .map_or_else(
        || ObjectPlace::get_forward(standing.direction),
        |body| body.get_camera().get_forward(),
      )
      .with_y(0.0)
      .normalize_or_zero();
    let carried: Vec3 = owner
      .and_then(|owner| self.world.stores.movers.get(owner))
      .map_or(Vec3::ZERO, Mover::get_velocity);
    let (ahead, up): (f32, f32) = Self::TOSS_SPEED;

    RigidBodyToss {
      velocity: carried + forward * ahead + Vec3::Y * up,
      spin,
      origin: standing.position,
    }
  }

  fn run_rigid_bodies<T: Send>(
    &mut self,
    time: LoopTime,
    run: impl FnOnce(&mut RigidBodiesContext<'_>) -> T + Send,
  ) -> T {
    let items = &self.static_data.items;
    let projectiles = &self.world.stores.projectiles;

    run(&mut RigidBodiesContext {
      time,
      bodies: &mut self.world.stores.rigid_bodies,
      objects: &mut self.world.objects,
      obstacles: &self.level.obstacles,
      solids: self.static_data.entities.get_solids(),
      shells: self.caches.shells_mut(),
      physics: &self.level.physics,
      get_mass: &|objects, id| {
        objects
          .get_entity(id)
          .and_then(|entity| items.get(entity))
          .map_or(Self::LEAST_ITEM_MASS, |item| item.weight.max(Self::LEAST_ITEM_MASS))
      },
      is_moved: &|id| projectiles.contains(id),
    })
  }
}
