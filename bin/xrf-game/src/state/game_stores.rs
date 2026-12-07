use xrf_game_ballistics::Bullet;
use xrf_game_combat::ViewState;
use xrf_game_health::HealthStores;
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_script::ScriptStores;
use xrf_game_weapons::{WeaponDifficulty, WeaponHolder, WeaponStores};
use xrf_game_world::{StateArchive, Store, WorldStores};

use crate::creature::attack_order::AttackOrder;

/// The game's per-object stores beside the registry, grouped by domain: the firearms and their holders, the bullets in
/// flight, creatures' condition, the views recoil turned, the attack orders creatures' controllers follow, and what
/// scripts keep per object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameStores {
  pub weapons: WeaponStores,
  /// Bullets in flight through the played level, in the order they were fired.
  pub bullets: Vec<Bullet>,
  pub health: HealthStores,
  /// The look of each creature with a view of its own beyond where its controller faces it: the player's alone, as
  /// only the actor's camera takes `CWeaponShotEffector`.
  pub views: Store<ViewState>,
  pub attacks: Store<AttackOrder>,
  pub scripts: ScriptStores,
}

impl GameStores {
  /// The stores of a game starting with `player`, a holder of firearms at the default difficulty with a view of its
  /// own, and nothing else.
  pub(crate) fn of_player(player: ObjectId) -> Self {
    let mut stores: Self = Self::default();

    stores
      .weapons
      .holders
      .insert(player, WeaponHolder::new(WeaponDifficulty::default()), 0);
    stores.views.insert(player, ViewState::default(), 0);

    stores
  }

  /// Forgets the rows of objects released or gone offline at `tick`. Bullets keep flying: a shooter released mid-flight
  /// leaves its bullets to land, as `CBulletManager` keeps them.
  pub(crate) fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    self.weapons.forget(lifecycle, tick);
    self.health.forget(lifecycle);
    self.views.forget(lifecycle);
    self.views.forget_offline(lifecycle);
    self.attacks.forget(lifecycle);
    self.attacks.forget_offline(lifecycle);
    self.scripts.forget(lifecycle);
  }
}

impl WorldStores for GameStores {
  fn archive(&self, archive: &mut dyn StateArchive) {
    let Self {
      weapons,
      bullets,
      health,
      views,
      attacks,
      scripts,
    } = self;

    archive.save("stores.weapons", weapons);
    archive.save("stores.bullets", bullets);
    archive.save("stores.health", health);
    archive.save("stores.views", views);
    archive.save("stores.attacks", attacks);
    // Read as they stand: a binder's `save` runs only at a real save, never for a digest.
    archive.save("stores.scripts", scripts);
  }
}
