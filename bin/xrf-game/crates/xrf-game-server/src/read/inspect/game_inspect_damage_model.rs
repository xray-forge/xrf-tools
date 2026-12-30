use xrf_game_contract::DamageTypes;
use xrf_game_health::{
  ArmorBullets, BoneProtections, CreatureCondition, CreatureDamageModel, CreatureWound, CreatureWounds,
  HitImmunitiesSource, SkinArmor,
};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::read::inspect::game_inspect_armor::GameInspectArmor;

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
  /// Bone armour of a stalker's visual; `None` without one.
  pub(crate) protections: Option<BoneProtections>,
  /// Hide of a monster; `None` for a creature without one.
  pub(crate) skin: Option<SkinArmor>,
  /// Worn outfit, then worn helmet.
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

  /// Copies `model` and the open `wounds`, with the armour's entities from `objects` and an immunity to each of
  /// `types`.
  pub(crate) fn of(
    model: &CreatureDamageModel<'_>,
    objects: &ObjectRegistry,
    wounds: Option<&CreatureWounds>,
    types: &DamageTypes,
  ) -> Self {
    Self {
      condition: model.condition.clone(),
      rank_factor: model.rank_factor,
      immunities: types
        .iter()
        .map(|(_, name)| (String::from(name), model.immunities.get(name)))
        .collect(),
      immunities_source: model.immunities_source,
      damage_taken: model.damage_taken,
      protections: model.protections.cloned(),
      skin: model.creature.health.skin,
      armors: model
        .armors
        .iter()
        .filter_map(|armor| GameInspectArmor::of(armor, objects))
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

  /// Describes the model, one fact a line. Armour is grouped by value; the reading lists every bone.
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

    if let Some(protections) = &self.protections {
      match Self::describe_bones(
        protections.get_default_armor(),
        protections.get_armors().into_iter().map(|(_, armor)| armor),
      ) {
        Some(bones) => lines.extend([
          format!("armour (visual): {bones}"),
          Self::describe_stopped(protections.hit_fraction, protections.ap_scale),
        ]),
        None => lines.push(String::from("armour (visual): none")),
      }
    }

    for armor in &self.armors {
      let label: String = format!(
        "{} {} at {:.2}, armour",
        armor.get_kind(),
        armor.entity,
        armor.condition
      );
      let bullets: &ArmorBullets = &armor.definition.bullets;

      match Self::describe_bones(bullets.default_armor, bullets.list_bones().map(|(_, armor)| armor)) {
        Some(bones) => lines.extend([
          format!("{label}: {bones}"),
          Self::describe_stopped(bullets.hit_fraction, bullets.piercing_scale),
        ]),
        None => lines.push(format!("{label}: none")),
      }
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

  /// Describes the number of bones at each armour, strongest first, then the `default` of the rest; `None` when no bone
  /// has armour.
  fn describe_bones(default: f32, armors: impl Iterator<Item = f32>) -> Option<String> {
    let mut groups: Vec<(f32, usize)> = Vec::new();

    for armor in armors {
      if armor.to_bits() == default.to_bits() {
        continue;
      }

      match groups
        .iter_mut()
        .find(|(grouped, _)| grouped.to_bits() == armor.to_bits())
      {
        Some((_, count)) => *count += 1,
        None => groups.push((armor, 1)),
      }
    }

    if groups.iter().all(|(armor, _)| *armor <= 0.0) && default <= 0.0 {
      return None;
    }

    groups.sort_unstable_by(|left, right| right.0.total_cmp(&left.0));

    let mut counted: Vec<String> = groups
      .into_iter()
      .map(|(armor, count)| format!("{armor:.2} on {count}"))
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
