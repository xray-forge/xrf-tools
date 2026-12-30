use serde::Serialize;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_contract::{BodyZones, DamageTypes};
use xrf_game_health::{CreatureDamage, HitTargetState};
use xrf_game_objects::ObjectId;

use crate::read::damage::game_harm_reading::GameHarmReading;
use crate::read::damage::game_hit_place::GameHitPlace;

/// Hit that a creature took, by the names of the game's definitions.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDamageTaken {
  /// Id of the creature, as `inspect` and `find` take it.
  pub(crate) object_id: u64,
  /// Id of the object that fired the shot or struck the blow; the creature's own for a fall.
  pub(crate) attacker_id: u64,
  /// Id of the weapon; null for a hit without one.
  pub(crate) weapon_id: Option<u64>,
  pub(crate) damage_type: String,
  /// Bone the hit landed on; null for none.
  pub(crate) bone: Option<String>,
  /// Body zones that hold the bone, by name; none for a bone outside every zone.
  pub(crate) zones: Vec<String>,
  /// Power of the hit before any stage.
  pub(crate) power: f32,
  pub(crate) armor_piercing: f32,
  /// Stages of the hit and its harm as weighed, with the size of the wound that opened.
  #[serde(flatten)]
  pub(crate) harm: GameHarmReading,
  /// State of the creature: `alive`, `spared` by its last chance, which keeps it from the loss of health, or `dead`
  /// before the hit, which then takes no health, opens no wound and adds to no attribute.
  pub(crate) target_state: &'static str,
  /// Health of the creature after the step.
  pub(crate) health: f32,
}

impl GameDamageTaken {
  pub(crate) const ALIVE: &'static str = "alive";
  pub(crate) const SPARED: &'static str = "spared";
  pub(crate) const DEAD: &'static str = "dead";

  /// Creates the reading of `damage`, with names from `types`, `zones` and `registry`; `None` for a type that `types`
  /// lack.
  pub(crate) fn of(
    damage: &CreatureDamage,
    types: &DamageTypes,
    zones: &BodyZones,
    registry: &AttributeRegistry,
  ) -> Option<Self> {
    Some(Self {
      object_id: damage.hit.target.get_raw(),
      attacker_id: damage.hit.owner.get_raw(),
      weapon_id: damage.hit.weapon.map(ObjectId::get_raw),
      damage_type: String::from(types.get_name(damage.hit.damage_type)?),
      bone: damage.hit.bone.clone(),
      zones: GameHitPlace::list_zones(damage.hit.bone.as_deref(), zones),
      power: damage.hit.power,
      armor_piercing: damage.hit.armor_piercing,
      harm: GameHarmReading::of(&damage.harm, damage.wound, registry),
      target_state: match damage.target_state {
        HitTargetState::Alive => Self::ALIVE,
        HitTargetState::Spared => Self::SPARED,
        HitTargetState::Dead => Self::DEAD,
      },
      health: damage.health,
    })
  }

  /// Describes the hit on one line, as `4 hit by 1 with 7 on bip01_head (head): bullet 0.500 → hide 0.050:
  /// takes 0.050 health; health 0.950`.
  pub(crate) fn describe(&self) -> String {
    format!(
      "{} hit {}{}: {}",
      self.object_id,
      self.describe_hit(),
      self.harm.describe_steps(),
      self.describe_outcome()
    )
  }

  /// Describes what became of the creature, as `takes 0.050 health; health 0.950`.
  pub(crate) fn describe_outcome(&self) -> String {
    match self.target_state {
      Self::DEAD => String::from("already dead"),
      Self::SPARED => format!(
        "{}; spared the loss of health, health {:.3}",
        self.harm.describe_effect(),
        self.health
      ),
      _ => format!("{}; health {:.3}", self.harm.describe_effect(), self.health),
    }
  }

  /// Describes the hit before any stage, as `by 1 with 7 on bip01_head (head): bullet 0.500`.
  pub(crate) fn describe_hit(&self) -> String {
    let weapon: String = self.weapon_id.map_or_else(String::new, |id| format!(" with {id}"));
    let bone: String = self.bone.as_ref().map_or_else(String::new, |bone| {
      format!(" on {}", GameHitPlace::describe(bone, &self.zones))
    });
    let piercing: String = if self.armor_piercing > 0.0 {
      format!(" piercing {:.3}", self.armor_piercing)
    } else {
      String::new()
    };

    format!(
      "by {}{weapon}{bone}: {} {:.3}{piercing}",
      self.attacker_id, self.damage_type, self.power
    )
  }
}
