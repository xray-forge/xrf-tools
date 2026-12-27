use xrf_game_contract::{MovementCapabilities, StaminaActivity};
use xrf_game_serialization::StateSerialize;

use crate::stamina::stamina_config::StaminaConfig;
use crate::stamina::stamina_load::StaminaLoad;

/// Stamina of a creature (xray16: power), from 0 to 1, with its latches and load, as X-Ray's `CActorCondition` keeps
/// it.
///
/// Each latch switches on below its threshold and off only above a higher one, so it never flickers at a boundary.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct Stamina {
  value: f32,
  /// Whether the creature cannot sprint or jump (`m_bCantSprint`).
  is_winded: bool,
  /// Whether the creature cannot move (`m_bCantWalk`).
  is_exhausted: bool,
  /// Whether the creature carries more than it can walk with (`IsCantWalkWeight`).
  is_overloaded: bool,
  /// Weight and equipment of the creature, which raise its costs and may stop it.
  load: StaminaLoad,
}

impl Default for Stamina {
  /// Creates full stamina without a load.
  fn default() -> Self {
    Self {
      value: 1.0,
      is_winded: false,
      is_exhausted: false,
      is_overloaded: false,
      load: StaminaLoad::default(),
    }
  }
}

impl Stamina {
  /// Returns the stamina from 0 to 1.
  pub fn get_value(&self) -> f32 {
    self.value
  }

  /// Sets the stamina to `value`, limited to 0 to 1, and updates the latches by the thresholds of `config`.
  pub fn set_value(&mut self, value: f32, config: &StaminaConfig) {
    self.value = value.clamp(0.0, 1.0);
    self.latch(config);
  }

  /// Returns whether the creature may sprint (`IsCantSprint`).
  pub fn can_sprint(&self) -> bool {
    !self.is_winded
  }

  /// Returns whether the creature may jump. X-Ray ties it to sprinting (`CanJump`).
  pub fn can_jump(&self) -> bool {
    !self.is_winded
  }

  /// Returns whether the creature may move: it is neither exhausted (`IsCantWalk`) nor overloaded (`IsCantWalkWeight`).
  pub fn can_walk(&self) -> bool {
    !self.is_exhausted && !self.is_overloaded
  }

  /// Returns whether the creature carries more than it can walk with, as of the last load (`CActor::MaxWalkWeight`).
  /// The limit is `max_walk_weight` plus the weight its outfit, backpack and belt add.
  pub fn is_overloaded(&self) -> bool {
    self.is_overloaded
  }

  pub fn get_load(&self) -> &StaminaLoad {
    &self.load
  }

  /// Sets the load of the creature and checks it against the walk weight of `config`. It must run before the creature
  /// moves.
  pub fn set_load(&mut self, load: StaminaLoad, config: &StaminaConfig) {
    self.is_overloaded = load.carried > config.max_walk_weight + load.extra;
    self.load = load;
  }

  /// Spends the stamina of `activity` over `game_seconds` (`ConditionWalk`, `ConditionStand`), and restores `restore`
  /// in a game second (`UpdateSatiety`). Worn items scale the cost of walking (`HitPowerEffect`).
  pub fn spend(&mut self, config: &StaminaConfig, activity: StaminaActivity, game_seconds: f32, restore: f32) {
    let factor: f32 = match activity {
      StaminaActivity::Standing => 0.0,
      StaminaActivity::Walking => 1.0,
      StaminaActivity::Running => config.run_factor,
      StaminaActivity::Sprinting => config.sprint_factor,
    };
    // Worn items scale the cost of walking and of its load, but not the cost of standing.
    let spent: f32 = if activity == StaminaActivity::Standing {
      config.stand_power * game_seconds
    } else {
      let carrying: f32 = self.get_load_cost(config.walk_weight_power, config.overweight_walk_factor);

      (config.walk_power + carrying) * factor * game_seconds * self.load.worn.get_factor()
    };
    self.set_value(self.value - spent + restore * game_seconds, config);
  }

  /// Spends the stamina of a jump, scaled by the worn items (`ConditionJump`). A heavier load costs more.
  pub fn jump(&mut self, config: &StaminaConfig) {
    let carrying: f32 = self.get_load_cost(config.jump_weight_power, config.overweight_jump_factor);

    self.set_value(
      self.value - (config.jump_power + carrying) * self.load.worn.get_factor(),
      config,
    );
  }

  /// Subtracts `amount`, the cost of a hit (`m_fDeltaPower`). Worn items do not reduce it.
  pub fn lose(&mut self, config: &StaminaConfig, amount: f32) {
    self.set_value(self.value - amount, config);
  }

  /// Adds `amount` from the effects of an item, which may be negative (`ChangePower`).
  pub fn change(&mut self, config: &StaminaConfig, amount: f32) {
    self.set_value(self.value + amount, config);
  }

  /// Returns the added cost of the load: `power` times the carried share of the carry limit, and times `overweight`
  /// past the limit.
  fn get_load_cost(&self, power: f32, overweight: f32) -> f32 {
    let share: f32 = self.load.get_share();

    power * share * if share > 1.0 { overweight } else { 1.0 }
  }

  /// Updates each latch by the thresholds of `config`.
  fn latch(&mut self, config: &StaminaConfig) {
    let StaminaConfig {
      sprint_begin,
      sprint_end,
      walk_begin,
      walk_end,
      ..
    } = *config;

    self.is_winded = Self::get_latched(self.is_winded, self.value, sprint_begin, sprint_end);
    self.is_exhausted = Self::get_latched(self.is_exhausted, self.value, walk_begin, walk_end);
  }

  /// Returns the new state of a latch: on below `begin`, off above `end`, and otherwise `is_on`.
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
  /// Creates the movement abilities of a creature from its stamina. An exhausted or overloaded creature cannot move,
  /// and a winded one cannot sprint or jump. A limp also depends on health, so it is not decided here.
  fn from(stamina: &Stamina) -> Self {
    Self {
      can_walk: stamina.can_walk(),
      can_run: true,
      can_sprint: stamina.can_sprint(),
      can_jump: stamina.can_jump(),
    }
  }
}
