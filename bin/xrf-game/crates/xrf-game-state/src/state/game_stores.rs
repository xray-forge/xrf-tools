use xrf_collections::OrderedMap;
use xrf_game_alife::AlifeState;
use xrf_game_animation::AnimationStores;
use xrf_game_attributes::CreatureAttributes;
use xrf_game_ballistics::{Bullet, Explosion, Projectile};
use xrf_game_behaviour::{AttackOrder, CreatureMemory, Stagger};
use xrf_game_body::CreatureBodies;
use xrf_game_collision::RigidBody;
use xrf_game_contract::{CreatureIntent, CreatureRequests, ViewState};
use xrf_game_death::Corpses;
use xrf_game_effects::{ActiveEffects, EffectRequests};
use xrf_game_health::HealthStores;
use xrf_game_inventory::InventoryStores;
use xrf_game_loop::LoopSystem;
use xrf_game_movement::{CharacterBody, Knockdown, MovementCamera, MovementMode, Mover};
use xrf_game_navigation::NavigationStores;
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry};
use xrf_game_relations::FactionId;
use xrf_game_script::ScriptStores;
use xrf_game_serialization::StateSerialize;
use xrf_game_sound::LastStepSound;
use xrf_game_vitals::Stamina;
use xrf_game_volumes::VolumeOccupants;
use xrf_game_weapons::{WeaponHolder, WeaponStores};
use xrf_game_world::{Online, Persistent, RowMut, Store};
use xrf_navigation_mesh::NavigationMesh;

/// Per-object stores of the game beside the registry, grouped by domain.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct GameStores {
  pub intents: Store<CreatureIntent, Online>,
  /// One-time requests to each creature from its controller or a script; only a creature with a request has a row. Each
  /// request waits for the next step of its system, through a save too if made after that step.
  pub requests: Store<CreatureRequests, Online>,
  /// Movers of all online creatures, including the player.
  pub movers: Store<Mover, Online>,
  /// Bodies of creatures moved by keys, in the physics world while on foot: only the player's, as others walk on the
  /// navigation mesh.
  pub character_bodies: Store<CharacterBody, Online>,
  /// Bodies off their feet: the living until they get up or go offline, and the dead while they lie.
  pub knockdowns: Store<Knockdown, Persistent>,
  pub stamina: Store<Stamina, Online>,
  /// Places of every owner's items, and what each holds in hand.
  pub inventory: InventoryStores,
  pub weapons: WeaponStores,
  /// Bullets in flight in the played level, in the order they were fired.
  pub bullets: Vec<Bullet>,
  /// Flight of each object thrown or launched, until it ends.
  pub projectiles: Store<Projectile, Online>,
  /// Motion of each loose item that falls. It goes offline with the item, and the fall goes on once it is back.
  pub rigid_bodies: Store<RigidBody, Persistent>,
  /// Queued explosions in the order they were set off, each due at the next ballistics step.
  pub explosions: Vec<Explosion>,
  pub health: HealthStores,
  /// Stored attribute values of each creature, and the modifiers its effects add.
  pub attributes: Store<CreatureAttributes, Online>,
  /// Lasting effects on each creature.
  pub effects: Store<ActiveEffects, Online>,
  /// Requests for the effects on each creature, each waiting for the next step of the effects as `requests` do.
  pub effect_requests: Store<EffectRequests, Online>,
  /// Turn of the look from the controller's heading: only the player's, as only the actor's camera takes
  /// `CWeaponShotEffector`.
  pub views: Store<ViewState, Online>,
  pub attacks: Store<AttackOrder, Online>,
  /// Wear of each creature hits can stagger, and its present stagger.
  pub staggers: Store<Stagger, Online>,
  /// Creatures each living creature has met, and where; never the player's.
  pub memories: Store<CreatureMemory, Online>,
  /// Read as they are: a binder's `save` runs only at a real save, never for a digest.
  pub scripts: ScriptStores,
  /// Last step sound of each object, which its next step on the same material does not repeat.
  pub last_steps: Store<LastStepSound, Persistent>,
  /// Patrol routes, formation slots and paths of creatures.
  pub navigation: NavigationStores,
  /// A-Life's countdown to its next update, its schedule and its last reports.
  pub alife: AlifeState,
  /// Cycle each walking creature plays.
  pub animation: AnimationStores,
  /// Bodies of online creatures: the bone shapes bullets meet.
  pub bodies: CreatureBodies,
  /// Creatures inside each volume of the played level.
  pub volumes: VolumeOccupants,
  /// Dead stalkers' bodies waiting to be released, in the order they died.
  pub corpses: Corpses,
  /// Faction of each person and squad. Those without a row have none.
  pub factions: Store<FactionId, Persistent>,
}

impl GameStores {
  /// Metres beside a creature that comes online within which it is put on the ground, past the ring of a large squad.
  const PLACING_REACH: f32 = 4.0;

  /// Creates the stores of a new game with only its `player`: moving in `mode`, its eye at `camera` and its heading
  /// from it, with full stamina, as a firearm holder with a view.
  pub(crate) fn of_player(player: ObjectId, camera: MovementCamera, mode: MovementMode) -> Self {
    let mut stores: Self = Self::default();
    let intent: CreatureIntent = CreatureIntent {
      heading: camera.get_heading(),
      ..CreatureIntent::default()
    };

    stores.intents.insert(player, intent, 0);
    stores.movers.insert(player, Mover::new(mode), 0);
    stores.character_bodies.insert(player, CharacterBody::new(camera), 0);
    stores.stamina.insert(player, Stamina::default(), 0);
    stores.weapons.holders.insert(player, WeaponHolder::default(), 0);
    stores.views.insert(player, ViewState::default(), 0);

    stores
  }

  /// Takes one part of every creature's requests at `tick`, returned by creature in id order.
  ///
  /// `take` takes the part from a row, or returns `None` without writing when the row has none. A row left empty is
  /// removed.
  pub(crate) fn take_requests<T>(
    &mut self,
    tick: u64,
    take: impl Fn(&mut RowMut<'_, CreatureRequests>) -> Option<T>,
  ) -> OrderedMap<ObjectId, T> {
    if self.requests.is_empty() {
      return OrderedMap::default();
    }

    let taken: OrderedMap<ObjectId, T> = self
      .requests
      .iter_mut(tick)
      .filter_map(|(id, mut row)| take(&mut row).map(|part| (id, part)))
      .collect();

    for id in taken.keys() {
      if self.requests.get(*id).is_some_and(CreatureRequests::is_empty) {
        self.requests.remove(*id);
      }
    }

    taken
  }

  /// Adds a mover to each creature `lifecycle` brought online at `tick` without one, and puts it on the ground of
  /// `mesh` beside it, as a camp or its squad's ring may lie off that ground. The player already has one, and the dead
  /// stay down where they lie.
  pub(crate) fn place_movers(
    &mut self,
    objects: &mut ObjectRegistry,
    mesh: Option<&NavigationMesh>,
    lifecycle: &ObjectLifecycle,
    tick: u64,
  ) {
    for id in lifecycle.get_online() {
      if objects.get_creatures().contains(*id) && !self.movers.contains(*id) {
        let lying: Option<ObjectPlace> = objects
          .get_place(*id)
          .filter(|_| self.knockdowns.contains(*id) && !objects.is_alive(*id));
        let mover: Mover = if let Some(place) = lying {
          Mover::lying_at(place.position)
        } else {
          // One brought back to life offline is up by now.
          self.knockdowns.remove(*id);
          Self::place_on_ground(objects, mesh, *id);

          Mover::new(MovementMode::NavWalk)
        };

        self.movers.insert(*id, mover, tick);
      }
    }
  }

  /// Moves creature `id` to the ground of `mesh` nearest to it, or leaves it where it is without any within
  /// [`Self::PLACING_REACH`].
  fn place_on_ground(objects: &mut ObjectRegistry, mesh: Option<&NavigationMesh>, id: ObjectId) {
    let Some(place) = objects.get_place(id) else {
      return;
    };

    if let Some(ground) = mesh.and_then(|mesh| mesh.find_landing(place.position, Self::PLACING_REACH)) {
      objects.move_to(
        id,
        ObjectPlace {
          position: ground.position,
          ..place
        },
      );
    }
  }

  /// Ends the goal sources, the path and the intent of creature `id` on its death. Its controller ends its attack,
  /// which releases the trigger.
  pub(crate) fn end_creature(&mut self, id: ObjectId) {
    self.navigation.end(id);
    self.intents.remove(id);
  }

  /// Drops data of the old level when another is entered. Rows of its objects go as those go offline (`Self::forget`),
  /// so only longer-lived data and data without an object is handled here.
  ///
  /// Every field is named, so a new one does not build until it is dropped or skipped with a reason.
  pub(crate) fn enter_level(&mut self) {
    let Self {
      bullets,
      explosions,
      corpses,
      alife,
      // Their objects belong to the old level and are released with it.
      projectiles: _,
      // Rows of online objects: only the player's remain, and it keeps them. `GameState::enter_level` resets its body
      // and view.
      intents: _,
      requests: _,
      movers: _,
      character_bodies: _,
      stamina: _,
      attributes: _,
      effects: _,
      effect_requests: _,
      views: _,
      attacks: _,
      staggers: _,
      memories: _,
      navigation: _,
      bodies: _,
      // Such rows, with a clock of the whole game.
      weapons: _,
      // Such rows, with data an object keeps while offline on any level.
      inventory: _,
      health: _,
      knockdowns: _,
      rigid_bodies: _,
      animation: _,
      scripts: _,
      last_steps: _,
      factions: _,
      // The next step tells that they exited the old level's volumes.
      volumes: _,
    } = self;

    // They belong to the old level, and xrf-engine also forgets its corpses on loading another.
    bullets.clear();
    explosions.clear();
    corpses.clear();
    alife.enter_level();
  }

  /// Forgets the rows of objects released or offline at `tick`, in every store but the seven skipped below, each by its
  /// policy. Every field is named, so a new one does not build until it is handled.
  pub(crate) fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    let Self {
      intents,
      requests,
      // `GameState::apply_deferred` has movement forget them, because the physics world holds the bodies' actors.
      movers: _,
      character_bodies: _,
      knockdowns: _,
      stamina,
      inventory,
      weapons,
      // They still land after their shooter is gone, as in `CBulletManager`.
      bullets: _,
      projectiles,
      rigid_bodies,
      explosions: _,
      health,
      attributes,
      // `GameState::apply_deferred` has the effects system forget them, because it tells each removal.
      effects: _,
      effect_requests,
      views,
      attacks,
      staggers,
      memories,
      scripts,
      last_steps,
      navigation,
      alife,
      animation,
      bodies,
      // The next step tells of their exit.
      volumes: _,
      corpses,
      factions,
    } = self;

    inventory.forget(lifecycle);
    intents.forget(lifecycle);
    requests.forget(lifecycle);
    stamina.forget(lifecycle);
    weapons.forget(lifecycle, tick);
    projectiles.forget(lifecycle);
    rigid_bodies.forget(lifecycle);
    health.forget(lifecycle);
    attributes.forget(lifecycle);
    effect_requests.forget(lifecycle);
    views.forget(lifecycle);
    attacks.forget(lifecycle);
    staggers.forget(lifecycle);
    memories.forget(lifecycle);
    scripts.forget(lifecycle);
    last_steps.forget(lifecycle);
    navigation.forget(lifecycle);
    alife.forget(lifecycle);
    animation.forget(lifecycle, tick);
    bodies.apply_deferred(lifecycle);
    corpses.forget(lifecycle);
    factions.forget(lifecycle);
  }
}
