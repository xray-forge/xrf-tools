use xrf_game_alife::AlifeState;
use xrf_game_animation::AnimationStores;
use xrf_game_attributes::CreatureAttributes;
use xrf_game_ballistics::Bullet;
use xrf_game_body::CreatureBodies;
use xrf_game_combat::ViewState;
use xrf_game_death::Corpses;
use xrf_game_effects::ActiveEffects;
use xrf_game_health::HealthStores;
use xrf_game_inventory::InventoryStores;
use xrf_game_loop::LoopSystem;
use xrf_game_movement::Mover;
use xrf_game_navigation::NavigationStores;
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_script::ScriptStores;
use xrf_game_sound::LastStepSound;
use xrf_game_vitals::Stamina;
use xrf_game_weapons::{WeaponDifficulty, WeaponHolder, WeaponStores};
use xrf_game_world::{StateArchive, Store, WorldStores};

use crate::creature::attack_order::AttackOrder;
use crate::creature::creature_intent::CreatureIntent;

/// The game's per-object stores beside the registry, grouped by domain: what creatures' controllers ask, their moving
/// bodies and stamina, the firearms and their holders, the bullets in flight, creatures' condition, their attribute
/// values and the effects on them, the views recoil turned, the attack orders creatures' controllers follow, what
/// scripts keep per object, and the corpses waiting to be released.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameStores {
  pub intents: Store<CreatureIntent>,
  /// The bodies movement moves in the physics world: the player's alone, as creatures walk by locomotion.
  pub movers: Store<Mover>,
  pub stamina: Store<Stamina>,
  /// Where every owner's held items stand and what each holds in hand.
  pub inventory: InventoryStores,
  pub weapons: WeaponStores,
  /// Bullets in flight through the played level, in the order they were fired.
  pub bullets: Vec<Bullet>,
  pub health: HealthStores,
  /// Each creature's stored attribute values and the modifiers its effects put on them.
  pub attributes: Store<CreatureAttributes>,
  /// The lasting effects on each creature.
  pub effects: Store<ActiveEffects>,
  /// The look of each creature with a view of its own beyond where its controller faces it: the player's alone, as
  /// only the actor's camera takes `CWeaponShotEffector`.
  pub views: Store<ViewState>,
  pub attacks: Store<AttackOrder>,
  pub scripts: ScriptStores,
  /// The step sound each object played last, which its next step on the same material never repeats.
  pub last_steps: Store<LastStepSound>,
  /// Creatures' patrol routes, formation slots, move requests and their statuses, and move targets.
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
  /// The stores of a game starting with `player` moving as `mover`, facing where its eye does, full of stamina, a
  /// holder of firearms at the default difficulty with a view of its own, and nothing else.
  pub(crate) fn of_player(player: ObjectId, mover: Mover) -> Self {
    let mut stores: Self = Self::default();
    let intent: CreatureIntent = CreatureIntent {
      heading: mover.get_camera().get_heading(),
      ..CreatureIntent::default()
    };

    stores.intents.insert(player, intent, 0);
    stores.movers.insert(player, mover, 0);
    stores.stamina.insert(player, Stamina::default(), 0);
    stores
      .weapons
      .holders
      .insert(player, WeaponHolder::new(WeaponDifficulty::default()), 0);
    stores.views.insert(player, ViewState::default(), 0);

    stores
  }

  /// Forgets the rows of objects released or gone offline at `tick`, movers left to movement, whose physics world
  /// holds their actors, and item places left to the inventory, which places what owners brought online hold. Bullets
  /// keep flying: a shooter released mid-flight leaves its bullets to land, as `CBulletManager` keeps them.
  pub(crate) fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    self.intents.forget(lifecycle);
    self.intents.forget_offline(lifecycle);
    self.stamina.forget(lifecycle);
    self.stamina.forget_offline(lifecycle);
    self.weapons.forget(lifecycle, tick);
    self.health.forget(lifecycle);
    self.attributes.forget(lifecycle);
    self.attributes.forget_offline(lifecycle);
    self.effects.forget(lifecycle);
    self.effects.forget_offline(lifecycle);
    self.views.forget(lifecycle);
    self.views.forget_offline(lifecycle);
    self.attacks.forget(lifecycle);
    self.attacks.forget_offline(lifecycle);
    self.scripts.forget(lifecycle);
    self.last_steps.forget(lifecycle);
    self.navigation.forget(lifecycle);
    self.alife.forget(lifecycle);
    self.animation.forget(lifecycle, tick);
    self.bodies.apply_deferred(lifecycle);
    self.corpses.forget(lifecycle);
  }
}

impl WorldStores for GameStores {
  fn archive(&self, archive: &mut dyn StateArchive) {
    let Self {
      intents,
      movers,
      stamina,
      inventory,
      weapons,
      bullets,
      health,
      attributes,
      effects,
      views,
      attacks,
      scripts,
      last_steps,
      navigation,
      alife,
      animation,
      bodies,
      corpses,
    } = self;

    archive.save("stores.intents", intents);
    archive.save("stores.movers", movers);
    archive.save("stores.stamina", stamina);
    archive.save("stores.inventory", inventory);
    archive.save("stores.weapons", weapons);
    archive.save("stores.bullets", bullets);
    archive.save("stores.health", health);
    archive.save("stores.attributes", attributes);
    archive.save("stores.effects", effects);
    archive.save("stores.views", views);
    archive.save("stores.attacks", attacks);
    // Read as they stand: a binder's `save` runs only at a real save, never for a digest.
    archive.save("stores.scripts", scripts);
    archive.save("stores.last_steps", last_steps);
    archive.save("stores.navigation", navigation);
    archive.save("stores.alife", alife);
    archive.save("stores.animation", animation);
    archive.save("stores.bodies", bodies);
    archive.save("stores.corpses", corpses);
  }
}
