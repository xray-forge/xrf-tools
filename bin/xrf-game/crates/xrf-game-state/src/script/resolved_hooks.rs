use xrf_error::XrfResult;
use xrf_game_alife::AlifeHooks;
use xrf_game_death::DeathHooks;
use xrf_game_health::HealthHooks;
use xrf_game_hooks::HookListing;
use xrf_game_inventory::InventoryHooks;
use xrf_game_script::{ScriptHooks, ScriptModule};
use xrf_game_simulation::{CharacterHooks, SimulationFunctions};
use xrf_game_sound::SoundHooks;
use xrf_game_weapons::WeaponHooks;

/// Every hook the game calls, resolved once at game start: each system's own, and those that open the game to scripts.
#[derive(Clone, Debug, Default)]
pub struct ResolvedHooks {
  pub alife: AlifeHooks,
  pub(crate) characters: CharacterHooks,
  pub(crate) death: DeathHooks,
  /// Condlist conditions by name.
  pub(crate) functions: SimulationFunctions,
  pub(crate) health: HealthHooks,
  pub inventory: InventoryHooks,
  pub(crate) scripts: ScriptHooks,
  pub(crate) sound: SoundHooks,
  pub(crate) weapons: WeaponHooks,
}

impl ResolvedHooks {
  /// Resolves the functions and callbacks of `module` over the systems' defaults.
  ///
  /// # Errors
  ///
  /// Returns an error of [`ScriptHooks::resolve`].
  pub fn resolve(module: &ScriptModule) -> XrfResult<Self> {
    Ok(Self {
      scripts: ScriptHooks::resolve(module)?,
      ..Self::default()
    })
  }

  /// Returns every hook with its kind and whether it is the default, in name order.
  pub fn list(&self) -> Vec<HookListing> {
    let mut listings: Vec<HookListing> = [
      self.alife.list(),
      self.characters.list(),
      self.death.list(),
      self.functions.list(),
      self.health.list(),
      self.inventory.list(),
      self.scripts.list(),
      self.sound.list(),
      self.weapons.list(),
    ]
    .concat();

    listings.sort_by(|first, second| first.name.cmp(&second.name));

    listings
  }
}
