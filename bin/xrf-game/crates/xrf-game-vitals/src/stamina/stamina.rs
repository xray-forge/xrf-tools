use xrf_game_archive::Archived;
use xrf_game_contract::{MovementCapabilities, StaminaActivity};

use crate::stamina::stamina_config::StaminaConfig;
use crate::stamina::stamina_load::StaminaLoad;

/// A creature's stamina (xray16: power) from 0 to 1 with its latches and load, as `CActorCondition` keeps it, a row of
/// the world; its settings are the game's `StaminaConfig`. Each latch switches on below its threshold and off only
/// above a higher one, so the creature cannot flicker at a boundary.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct Stamina {
  value: f32,
  /// Unable to sprint or jump (`m_bCantSprint`).
  is_winded: bool,
  /// Unable to move (`m_bCantWalk`).
  is_exhausted: bool,
  /// Unable to run (`m_bLimping`, its stamina half).
  is_limping: bool,
  /// Carrying more than it can walk with (`IsCantWalkWeight`).
  is_overloaded: bool,
  /// What the creature carries and wears, which weighs on its costs and may stop it.
  load: StaminaLoad,
}

impl Default for Stamina {
  /// Full stamina carrying nothing.
  fn default() -> Self {
    Self {
      value: 1.0,
      is_winded: false,
      is_exhausted: false,
      is_limping: false,
      is_overloaded: false,
      load: StaminaLoad::default(),
    }
  }
}

impl Stamina {
  /// Returns stamina from 0 to 1.
  pub fn get_value(&self) -> f32 {
    self.value
  }

  /// Sets stamina to `value`, held to 0 to 1, latched by `config`'s thresholds, as a console or a script would.
  pub fn set_value(&mut self, value: f32, config: &StaminaConfig) {
    self.value = value.clamp(0.0, 1.0);
    self.latch(config);
  }

  /// Returns whether the creature may sprint (`IsCantSprint`).
  pub fn can_sprint(&self) -> bool {
    !self.is_winded
  }

  /// Returns whether the creature may jump, which monolith ties to sprinting (`CanJump`).
  pub fn can_jump(&self) -> bool {
    !self.is_winded
  }

  /// Returns whether its stamina lets the creature run (`IsLimping`, its stamina half).
  pub fn can_run(&self) -> bool {
    !self.is_limping
  }

  /// Returns whether the creature may move at all: neither exhausted (`IsCantWalk`) nor overloaded
  /// (`IsCantWalkWeight`).
  pub fn can_walk(&self) -> bool {
    !self.is_exhausted && !self.is_overloaded
  }

  /// Returns whether the creature carries more than it can walk with: past `max_walk_weight` and what its outfit,
  /// backpack and belt add (`CActor::MaxWalkWeight`), as the last load set it.
  pub fn is_overloaded(&self) -> bool {
    self.is_overloaded
  }

  pub fn get_load(&self) -> &StaminaLoad {
    &self.load
  }

  /// Sets what the creature carries and wears, as its inventory tells it before it moves, weighed against `config`'s
  /// walk weight.
  pub fn set_load(&mut self, load: StaminaLoad, config: &StaminaConfig) {
    self.is_overloaded = load.carried > config.max_walk_weight + load.extra;
    self.load = load;
  }

  /// Spends stamina over `game_seconds` of `activity` (`ConditionWalk`, `ConditionStand`) and restores `restore` a
  /// game second, what satiety gives (`UpdateSatiety`), walking's cost through what the creature wears
  /// (`HitPowerEffect`).
  pub fn spend(&mut self, config: &StaminaConfig, (activity, game_seconds): (StaminaActivity, f32), restore: f32) {
    let factor: f32 = match activity {
      StaminaActivity::Standing => 0.0,
      StaminaActivity::Walking => 1.0,
      StaminaActivity::Running => config.run_factor,
      StaminaActivity::Sprinting => config.sprint_factor,
    };
    // Standing's power is not passed through the loss factor, walking's is, its load's cost with it.
    let spent: f32 = if activity == StaminaActivity::Standing {
      config.stand_power * game_seconds
    } else {
      let carrying: f32 = self.get_load_cost(config.walk_weight_power, config.overweight_walk_factor);

      (config.walk_power + carrying) * factor * game_seconds * self.load.worn.get_factor()
    };
    self.set_value(self.value - spent + restore * game_seconds, config);
  }

  /// Spends a jump's stamina, more with a heavier load, through what the creature wears (`ConditionJump`).
  pub fn jump(&mut self, config: &StaminaConfig) {
    let carrying: f32 = self.get_load_cost(config.jump_weight_power, config.overweight_jump_factor);

    self.set_value(
      self.value - (config.jump_power + carrying) * self.load.worn.get_factor(),
      config,
    );
  }

  /// Takes `amount` a hit cost (`m_fDeltaPower`), which no worn item lessens.
  pub fn lose(&mut self, config: &StaminaConfig, amount: f32) {
    self.set_value(self.value - amount, config);
  }

  /// Adds `amount` an item's effects gave, or below 0 took (`ChangePower`).
  pub fn change(&mut self, config: &StaminaConfig, amount: f32) {
    self.set_value(self.value + amount, config);
  }

  /// Returns the load's added cost: `power` in proportion to the carried share of the carry limit, times `overweight`
  /// past it.
  fn get_load_cost(&self, power: f32, overweight: f32) -> f32 {
    let share: f32 = self.load.get_share();

    power * share * if share > 1.0 { overweight } else { 1.0 }
  }

  /// Moves each latch by `config`'s thresholds.
  fn latch(&mut self, config: &StaminaConfig) {
    let StaminaConfig {
      sprint_begin,
      sprint_end,
      walk_begin,
      walk_end,
      limp_begin,
      limp_end,
      ..
    } = *config;

    self.is_winded = Self::get_latched(self.is_winded, self.value, sprint_begin, sprint_end);
    self.is_exhausted = Self::get_latched(self.is_exhausted, self.value, walk_begin, walk_end);
    self.is_limping = Self::get_latched(self.is_limping, self.value, limp_begin, limp_end);
  }

  /// Returns a latch that switches on below `begin` and off over `end`, else keeps `is_on`.
  fn get_latched(is_on: bool, value: f32, begin: f32, end: f32) -> bool {
    if value < begin {
      true
    } else if value > end {
      false
    } else {
      is_on
    }
  }
}

impl From<&Stamina> for MovementCapabilities {
  /// What `stamina`'s latches and load let its creature do: move unless exhausted or overloaded, run unless limping,
  /// sprint and jump unless winded.
  fn from(stamina: &Stamina) -> Self {
    Self {
      can_walk: stamina.can_walk(),
      can_run: stamina.can_run(),
      can_sprint: stamina.can_sprint(),
      can_jump: stamina.can_jump(),
    }
  }
}
