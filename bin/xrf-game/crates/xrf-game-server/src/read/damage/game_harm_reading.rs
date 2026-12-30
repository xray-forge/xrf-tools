use serde::Serialize;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_health::CreatureHarm;

use crate::read::damage::game_attribute_gain::GameAttributeGain;
use crate::read::damage::game_hit_step_reading::GameHitStepReading;

/// Way a hit was weighed and what it does, as the history of damage and the damage table show it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameHarmReading {
  /// Stages that changed the power, in order. One that left it as it was is not listed.
  pub(crate) steps: Vec<GameHitStepReading>,
  /// Power left after every stage.
  pub(crate) power_left: f32,
  /// Health the hit takes from a living creature that is not spared.
  pub(crate) health_lost: f32,
  /// Stamina the hit takes.
  pub(crate) stamina_lost: f32,
  /// Attribute the hit adds to, such as radiation; null for a damage type that fills none.
  pub(crate) added: Option<GameAttributeGain>,
  /// Size of the wound; 0 for none. A hit that lands opens 0.5 to 1.5 of the size it is weighed at, by chance.
  pub(crate) wound: f32,
}

impl GameHarmReading {
  /// Creates the reading of `harm` with a wound of size `wound`, and the names of attributes from `registry`.
  pub(crate) fn of(harm: &CreatureHarm, wound: f32, registry: &AttributeRegistry) -> Self {
    Self {
      steps: harm
        .steps
        .iter()
        .map(|step| GameHitStepReading::of(step, registry))
        .collect(),
      power_left: harm.power_left,
      health_lost: harm.lost,
      stamina_lost: harm.power_lost,
      added: harm.filled.and_then(|(attribute, amount)| {
        Some(GameAttributeGain {
          attribute: registry.get(attribute)?.name.to_string(),
          amount,
        })
      }),
      wound,
    }
  }

  /// Describes the power after each stage, then the harm, as ` → hide 0.200: takes 0.100 health`.
  pub(crate) fn describe(&self) -> String {
    format!("{}: {}", self.describe_steps(), self.describe_effect())
  }

  /// Describes the power after each stage, as ` → hide 0.200 → immunity 0.100`; empty for a hit that nothing changed.
  pub(crate) fn describe_steps(&self) -> String {
    self
      .steps
      .iter()
      .map(|step| format!(" → {}", step.describe()))
      .collect()
  }

  /// Describes what the hit does, as `takes 0.100 health, wounds by 0.100`.
  pub(crate) fn describe_effect(&self) -> String {
    let mut taken: Vec<String> = Vec::new();

    if self.health_lost != 0.0 {
      taken.push(format!("takes {:.3} health", self.health_lost));
    }

    if self.stamina_lost != 0.0 {
      taken.push(format!("takes {:.3} stamina", self.stamina_lost));
    }

    if self.wound != 0.0 {
      taken.push(format!("wounds by {:.3}", self.wound));
    }

    if let Some(GameAttributeGain { attribute, amount }) = self.added.as_ref().filter(|added| added.amount != 0.0) {
      taken.push(format!("adds {amount:.3} {attribute}"));
    }

    if taken.is_empty() {
      taken.push(String::from("does nothing"));
    }

    taken.join(", ")
  }
}
