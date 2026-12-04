use xrf_game_objects::{StateDigest, StateHasher};

use crate::stamina::stamina_activity::StaminaActivity;
use crate::stamina::stamina_config::StaminaConfig;
use crate::stamina::stamina_load::StaminaLoad;

/// The player's stamina (xray16: power) from 0 to 1 with its settings and latches, as `CActorCondition` keeps it. Each
/// latch switches on below its threshold and off only above a higher one, so the actor cannot flicker at a boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamina {
  config: StaminaConfig,
  value: f32,
  /// Unable to sprint or jump (`m_bCantSprint`).
  is_winded: bool,
  /// Unable to move (`m_bCantWalk`).
  is_exhausted: bool,
  /// Unable to run (`m_bLimping`, its stamina half).
  is_limping: bool,
  /// What the actor carries, which weighs on its costs and may stop it.
  load: StaminaLoad,
}

impl Default for Stamina {
  fn default() -> Self {
    Self::new(StaminaConfig::default())
  }
}

impl StateDigest for Stamina {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      config,
      value,
      is_winded,
      is_exhausted,
      is_limping,
      load,
    } = self;

    config.digest(hasher);
    value.digest(hasher);
    is_winded.digest(hasher);
    is_exhausted.digest(hasher);
    is_limping.digest(hasher);
    load.digest(hasher);
  }
}

impl Stamina {
  /// Share of a loss taken with no outfit, helmet or backpack: monolith's `power_loss_bias` 0.25, its factor applied to
  /// the three items' losses at zero (`HitPowerEffect`).
  const UNEQUIPPED_LOSS: f32 = 0.25;

  /// Satiety, full until food and hunger exist.
  const SATIETY: f32 = 1.0;

  /// Creates full stamina with `config`.
  pub fn new(config: StaminaConfig) -> Self {
    Self {
      config,
      value: 1.0,
      is_winded: false,
      is_exhausted: false,
      is_limping: false,
      load: StaminaLoad::default(),
    }
  }

  pub fn get_config(&self) -> &StaminaConfig {
    &self.config
  }

  /// Returns stamina from 0 to 1.
  pub fn get_value(&self) -> f32 {
    self.value
  }

  /// Sets stamina to `value`, held to 0 to 1, as a console or a script would.
  pub fn set_value(&mut self, value: f32) {
    self.value = value.clamp(0.0, 1.0);
    self.latch();
  }

  /// Returns whether the actor may sprint (`IsCantSprint`).
  pub fn can_sprint(&self) -> bool {
    !self.is_winded
  }

  /// Returns whether the actor may jump, which monolith ties to sprinting (`CanJump`).
  pub fn can_jump(&self) -> bool {
    !self.is_winded
  }

  /// Returns whether the actor may run (`IsLimping`).
  pub fn can_run(&self) -> bool {
    !self.is_limping
  }

  /// Returns whether the actor may move at all: neither exhausted (`IsCantWalk`) nor overloaded (`IsCantWalkWeight`).
  pub fn can_walk(&self) -> bool {
    !self.is_exhausted && !self.is_overloaded()
  }

  /// Returns whether the actor carries more than it can walk with: past `max_walk_weight` and what its outfit, backpack
  /// and belt add (`CActor::MaxWalkWeight`).
  pub fn is_overloaded(&self) -> bool {
    self.load.carried > self.config.max_walk_weight + self.load.extra
  }

  pub fn get_load(&self) -> &StaminaLoad {
    &self.load
  }

  /// Sets what the actor carries, as its inventory tells it before the actor moves.
  pub fn set_load(&mut self, load: StaminaLoad) {
    self.load = load;
  }

  /// Spends and restores stamina over `game_seconds` of `activity` (`ConditionWalk`, `ConditionStand`,
  /// `UpdateSatiety`).
  pub fn spend(&mut self, activity: StaminaActivity, game_seconds: f32) {
    let config: &StaminaConfig = &self.config;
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

      (config.walk_power + carrying) * factor * game_seconds * Self::UNEQUIPPED_LOSS
    };
    let restored: f32 = config.satiety_restore * Self::SATIETY * game_seconds;

    self.set_value(self.value - spent + restored);
  }

  /// Spends a jump's stamina, more with a heavier load (`ConditionJump`).
  pub fn jump(&mut self) {
    let carrying: f32 = self.get_load_cost(self.config.jump_weight_power, self.config.overweight_jump_factor);

    self.set_value(self.value - (self.config.jump_power + carrying) * Self::UNEQUIPPED_LOSS);
  }

  /// Returns the load's added cost: `power` in proportion to the carried share of the carry limit, times `overweight`
  /// past it.
  fn get_load_cost(&self, power: f32, overweight: f32) -> f32 {
    let share: f32 = self.load.get_share();

    power * share * if share > 1.0 { overweight } else { 1.0 }
  }

  /// Moves each latch by its thresholds.
  fn latch(&mut self) {
    let StaminaConfig {
      sprint_begin,
      sprint_end,
      walk_begin,
      walk_end,
      limp_begin,
      limp_end,
      ..
    } = self.config;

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
