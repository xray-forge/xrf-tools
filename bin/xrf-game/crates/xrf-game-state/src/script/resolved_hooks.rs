use xrf_error::XrfResult;
use xrf_game_alife::AlifeHooks;
use xrf_game_death::DeathHooks;
use xrf_game_health::HealthHooks;
use xrf_game_hooks::HookListing;
use xrf_game_inventory::InventoryHooks;
use xrf_game_script::{EventDefinitions, ScriptHooks, ScriptModule};
use xrf_game_simulation::CharacterHooks;
use xrf_game_sound::SoundHooks;
use xrf_game_weapons::WeaponHooks;

/// Every hook the game calls, resolved once at game start: each system's own, and those that open the game to scripts.
#[derive(Clone, Debug, Default)]
pub struct ResolvedHooks {
  pub alife: AlifeHooks,
  pub(crate) characters: CharacterHooks,
  pub(crate) death: DeathHooks,
  pub(crate) health: HealthHooks,
  pub inventory: InventoryHooks,
  pub scripts: ScriptHooks,
  pub(crate) sound: SoundHooks,
  pub(crate) weapons: WeaponHooks,
}

impl ResolvedHooks {
  /// Resolves what the scripts of `modules` define for `events`, in load order, beside the systems' defaults.
  ///
  /// # Errors
  ///
  /// Returns an error of [`ScriptHooks::resolve`].
  pub fn resolve(modules: &[ScriptModule], events: &EventDefinitions) -> XrfResult<Self> {
    Ok(Self {
      scripts: ScriptHooks::resolve(modules, events)?,
      ..Self::default()
    })
  }

  /// Returns every hook of the systems with its kind and whether it is the default, in name order.
  pub fn list(&self) -> Vec<HookListing> {
    let mut listings: Vec<HookListing> = [
      self.alife.list(),
      self.characters.list(),
      self.death.list(),
      self.health.list(),
      self.inventory.list(),
      self.sound.list(),
      self.weapons.list(),
    ]
    .concat();

    listings.sort_by(|first, second| first.name.cmp(&second.name));

    listings
  }
}
