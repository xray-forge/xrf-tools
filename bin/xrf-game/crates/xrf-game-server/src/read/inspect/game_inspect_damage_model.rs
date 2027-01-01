use serde::{Serialize, Serializer};
use xrf_game_health::{
  ArmorBullets, ArmorDefinition, ArmorPlate, CreatureCondition, CreatureDamageModel, CreatureWound, CreatureWounds,
  DamageRules, HitImmunitiesSource, SkinArmor,
};
use xrf_game_inventory::Inventory;
use xrf_game_objects::ObjectId;

use crate::read::inspect::game_inspect_armor::GameInspectArmor;
use crate::read::inspect::game_inspect_damage_model_reading::GameInspectDamageModelReading;

/// Damage model of an inspected creature: what weighs its hits, its last chance, its open wounds and its
/// last attacker.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectDamageModel {
  pub(crate) condition: CreatureCondition,
  /// Factor of a stalker's rank; `None` for a creature without rank.
  pub(crate) rank_factor: Option<f32>,
  /// Factor on the hits of each damage type, in the order of the types.
  pub(crate) immunities: Vec<(String, f32)>,
  pub(crate) immunities_source: HitImmunitiesSource,
  /// Multiplier of every hit after armour and immunity, by the difficulty; 1 for every creature but the player.
  pub(crate) damage_taken: f32,
  /// Armour of a stalker's visual; `None` without one.
  pub(crate) visual_armor: Option<ArmorDefinition>,
  /// Hide of a monster; `None` for a creature without one.
  pub(crate) skin: Option<SkinArmor>,
  /// Armour it wears, in the order it weakens a hit.
  pub(crate) armors: Vec<GameInspectArmor>,
  /// Last tick on which a spared creature takes no damage; `None` when not spared.
  pub(crate) spared_until: Option<u64>,
  /// Owner of the last hit, whom its death would name; `None` when not hit since it came online.
  pub(crate) last_attacker: Option<ObjectId>,
  /// Open wounds, in the order they opened.
  pub(crate) wounds: CreatureWounds,
}

impl GameInspectDamageModel {
  /// Items on one line of a wrapped list.
  const ITEMS_PER_LINE: usize = 4;

  /// Copies `model` and the open `wounds`, with the armour's slots from `inventory` and the immunity to the
  /// type of each of `rules`.
  pub(crate) fn of(
    model: &CreatureDamageModel<'_>,
    inventory: Inventory<'_>,
    wounds: Option<&CreatureWounds>,
    rules: &DamageRules,
  ) -> Self {
    Self {
      condition: model.condition.clone(),
      rank_factor: model.rank_factor,
      immunities: rules
        .iter()
        .map(|rule| (rule.name.clone(), model.immunities.get(rule)))
        .collect(),
      immunities_source: model.immunities_source,
      damage_taken: model.damage_taken,
      visual_armor: model.visual_armor.cloned(),
      skin: model.creature.health.skin,
      armors: model
        .armors
        .iter()
        .filter_map(|armor| GameInspectArmor::of(armor, inventory, rules))
        .collect(),
      spared_until: model.spared_until,
      last_attacker: model.last_hit.map(|hit| hit.owner),
      wounds: wounds.cloned().unwrap_or_default(),
    }
  }

  /// Returns the health its open wounds take in a game second.
  pub(crate) fn get_bleeding(&self) -> f32 {
    self.wounds.get_bleeding(self.condition.bleeding_factor) * self.condition.bleeding_rate
  }

  /// Describes the model, one fact a line. Armour is told by plate; the reading lists every bone.
  pub(crate) fn describe(&self) -> Vec<String> {
    let condition: &CreatureCondition = &self.condition;
    let mut first: String = format!("hit share {:.2}, ", condition.health_share);

    if condition.last_chance_health > 0.0 {
      first.push_str(&format!(
        "last chance above {:.2}: left at {:.2} for {} ms",
        condition.killing_hit_threshold,
        condition.last_chance_health,
        condition.get_invulnerable_time().as_millis()
      ));
    } else {
      first.push_str("no last chance");
    }

    if let Some(tick) = self.spared_until {
      first.push_str(&format!(", spared to tick {tick}"));
    }

    let mut lines: Vec<String> = vec![first, self.describe_bleeding()];

    lines.extend(self.describe_wound_rates());

    if let Some(factor) = self.rank_factor {
      lines.push(format!("rank ×{factor:.2}"));
    }

    lines.extend(self.describe_immunities());

    if (self.damage_taken - 1.0).abs() > f32::EPSILON {
      lines.push(format!("damage taken (difficulty) ×{:.2}", self.damage_taken));
    }

    if let Some(armor) = &self.visual_armor {
      lines.extend(Self::describe_armor("armour (visual)", &armor.bullets));
    }

    for armor in &self.armors {
      let label: String = format!("{} {} at {:.2}, armour", armor.slot, armor.entity, armor.condition);

      lines.extend(Self::describe_armor(&label, &armor.bullets));
    }

    if let Some(skin) = self.skin {
      lines.push(format!(
        "hide armour {:.2}, stopped bullet keeps {:.2}",
        skin.armor, skin.hit_fraction
      ));
    }

    lines
  }

  /// Describes the bleeding: the health lost in a game second, then the bone and size of each wound, and the last
  /// attacker.
  fn describe_bleeding(&self) -> String {
    let wounds: &[CreatureWound] = self.wounds.get_wounds();
    let attacker: String = self
      .last_attacker
      .map(|attacker| format!("; last hit by {attacker}"))
      .unwrap_or_default();

    if wounds.is_empty() {
      return format!("no wounds{attacker}");
    }

    let listed: Vec<String> = wounds
      .iter()
      .map(|wound| format!("{} {:.3}", wound.bone.as_deref().unwrap_or("no bone"), wound.get_size()))
      .collect();

    format!(
      "bleeding {:.4}/game s: {}{attacker}",
      self.get_bleeding(),
      listed.join(", ")
    )
  }

  /// Describes the wound rates: bleeding and health regained, then healing.
  fn describe_wound_rates(&self) -> [String; 2] {
    let condition: &CreatureCondition = &self.condition;
    let factor: String = if (condition.bleeding_factor - 1.0).abs() > f32::EPSILON {
      format!(" ×{:.2}", condition.bleeding_factor)
    } else {
      String::new()
    };

    [
      format!(
        "bleeds {:.4}{factor} × wound size, regains {:.5}/game s",
        condition.bleeding_rate, condition.health_restore_rate
      ),
      format!(
        "wounds heal {:.4}/game s, close below {:.4}",
        condition.wound_healing_rate, condition.min_wound_size
      ),
    ]
  }

  /// Returns the word for the source of the immunities. Only difficulties override a creature's.
  pub(crate) fn get_source_name(source: HitImmunitiesSource) -> &'static str {
    match source {
      HitImmunitiesSource::Creature => "creature",
      HitImmunitiesSource::Visual => "visual",
      HitImmunitiesSource::Overrides => "difficulty",
    }
  }

  /// Describes the source of the immunities and each factor other than 1, a few to a line.
  fn describe_immunities(&self) -> Vec<String> {
    let source: &str = Self::get_source_name(self.immunities_source);
    let weakened: Vec<String> = self
      .immunities
      .iter()
      .filter(|(_, factor)| (factor - 1.0).abs() > f32::EPSILON)
      .map(|(damage_type, factor)| format!("{damage_type} {factor:.2}"))
      .collect();

    if weakened.is_empty() {
      return vec![format!("immunities ({source}): all whole")];
    }

    let mut lines: Vec<String> = weakened
      .chunks(Self::ITEMS_PER_LINE)
      .map(|chunk| format!("  {}", chunk.join(", ")))
      .collect();

    lines[0] = format!("immunities ({source}): {}", lines[0].trim_start());

    lines
  }

  /// Describes `bullets` under `label`: the bones at each armour, then what a stopped bullet keeps.
  fn describe_armor(label: &str, bullets: &ArmorBullets) -> Vec<String> {
    match Self::describe_plates(bullets) {
      Some(bones) => vec![
        format!("{label}: {bones}"),
        Self::describe_stopped(bullets.hit_fraction, bullets.piercing_scale),
      ],
      None => vec![format!("{label}: none")],
    }
  }

  /// Describes the number of bones under each plate of `bullets` with its body zones, strongest first, then the armour
  /// of the rest; `None` when no bone has armour.
  fn describe_plates(bullets: &ArmorBullets) -> Option<String> {
    let default: f32 = bullets.default_armor;
    let mut plates: Vec<&ArmorPlate> = bullets
      .plates
      .iter()
      .filter(|plate| plate.armor.to_bits() != default.to_bits())
      .collect();

    if plates.iter().all(|plate| plate.armor <= 0.0) && default <= 0.0 {
      return None;
    }

    plates.sort_by(|left, right| right.armor.total_cmp(&left.armor));

    let mut counted: Vec<String> = plates
      .into_iter()
      .map(|plate| {
        let zones: Vec<&str> = plate.zones.iter().map(|zone| zone.get_name()).collect();
        let count: usize = plate.bones.len();

        if zones.is_empty() {
          format!("{:.2} on {count}", plate.armor)
        } else {
          // The count holds bones named beside the zones too.
          format!("{:.2} on {count} (incl. {})", plate.armor, zones.join(", "))
        }
      })
      .collect();

    counted.push(format!("{default:.2} elsewhere"));

    Some(counted.join(", "))
  }

  /// Describes a bullet against bone armour: the `hit_fraction` a stopped one keeps, and the `piercing_scale` of one
  /// that passes.
  fn describe_stopped(hit_fraction: f32, piercing_scale: f32) -> String {
    format!("  stopped bullet keeps {hit_fraction:.2}, AP scale {piercing_scale:.2}")
  }
}

impl Serialize for GameInspectDamageModel {
  /// Writes the model as agents read it: armour by bone, where its lines tell it by plate.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    GameInspectDamageModelReading::of(self).serialize(serializer)
  }
}
