use xrf_collections::OrderedMap;
use xrf_game_alife::AlifeState;
use xrf_game_animation::AnimationStores;
use xrf_game_archive::Archived;
use xrf_game_attributes::CreatureAttributes;
use xrf_game_ballistics::{Blast, Bullet};
use xrf_game_behaviour::{AttackOrder, CreatureMemory, Stagger};
use xrf_game_body::CreatureBodies;
use xrf_game_contract::{CreatureIntent, CreatureRequests, ViewState};
use xrf_game_death::Corpses;
use xrf_game_effects::ActiveEffects;
use xrf_game_health::HealthStores;
use xrf_game_inventory::InventoryStores;
use xrf_game_loop::LoopSystem;
use xrf_game_movement::{CharacterBody, Knockdown, MovementCamera, MovementMode, Mover};
use xrf_game_navigation::NavigationStores;
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRegistry};
use xrf_game_script::ScriptStores;
use xrf_game_sound::LastStepSound;
use xrf_game_vitals::Stamina;
use xrf_game_weapons::{WeaponHolder, WeaponStores};
use xrf_game_world::{Online, Persistent, RowMut, Store};

/// The game's per-object stores beside the registry, grouped by domain: what creatures' controllers hold and ask, their
/// moving and fallen bodies and stamina, the firearms and their holders, the bullets in flight and blasts to go off,
/// creatures' condition, their attribute values and the effects on them, the views recoil turned, the attack orders
/// creatures' controllers follow, what creatures remember, what scripts keep per object, and the corpses waiting to be
/// released.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct GameStores {
  pub intents: Store<CreatureIntent, Online>,
  /// What each creature is asked to do once, by its controller or a script; only a creature asked something has a row.
  /// Each part waits for the next step of the system taking it, through a save too when asked after that step ran.
  pub requests: Store<CreatureRequests, Online>,
  /// How each online creature moves, the player among them.
  pub movers: Store<Mover, Online>,
  /// The bodies of creatures moved by keys, in the physics world on foot: the player's alone, as others walk on the
  /// AI map.
  pub character_bodies: Store<CharacterBody, Online>,
  /// The bodies off their feet: of the living until they get up or go offline, and of the dead while they lie.
  pub knockdowns: Store<Knockdown, Persistent>,
  pub stamina: Store<Stamina, Online>,
  /// Where every owner's held items stand and what each holds in hand.
  pub inventory: InventoryStores,
  pub weapons: WeaponStores,
  /// Bullets in flight through the played level, in the order they were fired.
  pub bullets: Vec<Bullet>,
  /// Blasts to go off, in the order they were set off: each at the next step of ballistics.
  pub blasts: Vec<Blast>,
  pub health: HealthStores,
  /// Each creature's stored attribute values and the modifiers its effects put on them.
  pub attributes: Store<CreatureAttributes, Online>,
  /// The lasting effects on each creature.
  pub effects: Store<ActiveEffects, Online>,
  /// The look of each creature with a view of its own beyond where its controller faces it: the player's alone, as
  /// only the actor's camera takes `CWeaponShotEffector`.
  pub views: Store<ViewState, Online>,
  pub attacks: Store<AttackOrder, Online>,
  /// How far hits wore down each creature they can stagger, and what it staggers by.
  pub staggers: Store<Stagger, Online>,
  /// Who each creature met and where; only a living one that met someone has a row, and the player never.
  pub memories: Store<CreatureMemory, Online>,
  /// Read as they stand: a binder's `save` runs only at a real save, never for a digest.
  pub scripts: ScriptStores,
  /// The step sound each object played last, which its next step on the same material never repeats.
  pub last_steps: Store<LastStepSound, Persistent>,
  /// Creatures' patrol routes, formation slots and paths.
  pub navigation: NavigationStores,
  /// A-Life's countdown to its next update, its schedule and its last reports.
  pub alife: AlifeState,
  /// The cycle each walking creature plays.
  pub animation: AnimationStores,
  /// Each online creature's body, the bone shapes bullets meet.
  pub bodies: CreatureBodies,
  /// Dead stalkers' bodies waiting to be released, in the order they died.
  pub corpses: Corpses,
}

impl GameStores {
  /// The stores of a game starting with `player` moving in `mode`, its eye at `camera` and facing where that does, full
  /// of stamina, a holder of firearms with a view of its own, and nothing else.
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

  /// Takes one part of every creature's requests at `tick`, answering it by creature in id order. `take` takes the part
  /// from a row, or answers `None`, writing nothing, for a row that asks nothing of it; a row left empty is removed.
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

  /// Gives each creature `lifecycle` brought online at `tick` that has no mover one that walks on the AI map: every one
  /// but the player, whose game began with its own, and the dead, who lie as they did.
  pub(crate) fn place_movers(&mut self, objects: &ObjectRegistry, lifecycle: &ObjectLifecycle, tick: u64) {
    for id in lifecycle.get_online() {
      if objects.get_creatures().contains(*id) && !self.movers.contains(*id) {
        let mode: MovementMode = if self.knockdowns.contains(*id) {
          MovementMode::Down
        } else {
          MovementMode::NavWalk
        };

        self.movers.insert(*id, Mover::new(mode), tick);
      }
    }
  }

  /// Ends what drives creature `id`, as its death does: its goal sources and path, and its intent, so its body asks for
  /// nothing more. Its attack its controller ends, which lets its trigger go.
  pub(crate) fn end_creature(&mut self, id: ObjectId) {
    self.navigation.end(id);
    self.intents.remove(id);
  }

  /// Drops what belongs to the level left as another is entered. Rows of the objects left go as those go offline
  /// (`Self::forget`), so only what outlives its object's online time, or is keyed by no object, is decided here. Every
  /// field is named, so a new one does not build until it is dropped here or skipped with a reason.
  pub(crate) fn enter_level(&mut self) {
    let Self {
      bullets,
      blasts,
      corpses,
      alife,
      // Online objects' alone, so the player's are left, which it takes along; its body and the view are stood anew by
      // `GameState::enter_level`.
      intents: _,
      requests: _,
      movers: _,
      character_bodies: _,
      stamina: _,
      attributes: _,
      effects: _,
      views: _,
      attacks: _,
      staggers: _,
      memories: _,
      navigation: _,
      bodies: _,
      // Beside such rows, a count and a clock of the whole game.
      inventory: _,
      weapons: _,
      // Beside such rows, what an object keeps offline, on whatever level it stands.
      health: _,
      knockdowns: _,
      animation: _,
      scripts: _,
      last_steps: _,
    } = self;

    // They fly and lie on the level left, as xrf-engine forgets its corpses on loading another.
    bullets.clear();
    blasts.clear();
    corpses.clear();
    alife.enter_level();
  }

  /// Forgets the rows of objects released or gone offline at `tick` in every store but five, each by its policy. Every
  /// field is named, so a new one does not build until it is forgotten here or skipped with a reason.
  pub(crate) fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    let Self {
      intents,
      requests,
      // Movement forgets them, with the physics world that holds the bodies' actors, in `GameState::apply_deferred`.
      movers: _,
      character_bodies: _,
      knockdowns: _,
      stamina,
      inventory,
      weapons,
      // They land after their shooter goes, as `CBulletManager` keeps them.
      bullets: _,
      blasts: _,
      health,
      attributes,
      effects,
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
      corpses,
    } = self;

    inventory.forget(lifecycle);
    intents.forget(lifecycle);
    requests.forget(lifecycle);
    stamina.forget(lifecycle);
    weapons.forget(lifecycle, tick);
    health.forget(lifecycle);
    attributes.forget(lifecycle);
    effects.forget(lifecycle);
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
  }
}
