use xrf_game_health::{
  ArmorBullets, BoneProtections, CreatureCondition, CreatureDamageModel, CreatureWound, CreatureWounds, HitImmunities,
  SkinArmor,
};
use xrf_game_objects::ObjectRegistry;

use crate::read::inspect::game_inspect_armor::GameInspectArmor;

/// What weighs an inspected creature's hits, copied from health by the inspect read between two ticks: its condition,
/// a stalker's rank factor, the immunities in force, a stalker's bone armour or a monster's hide, the outfit and helmet
/// it wears, its last chance, and the wounds it bleeds by.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectDamageModel {
  pub(crate) condition: CreatureCondition,
  /// `None` for a creature rank does not weigh.
  pub(crate) rank_factor: Option<f32>,
  pub(crate) immunities: HitImmunities,
  /// Whether `immunities` are the visual's rather than the section's.
  pub(crate) is_visual_immunities: bool,
  /// A stalker's bone armour from its visual; `None` without one.
  pub(crate) protections: Option<BoneProtections>,
  /// A monster's hide; `None` for a creature without one.
  pub(crate) skin: Option<SkinArmor>,
  /// The outfit, then the helmet, it wears.
  pub(crate) armors: Vec<GameInspectArmor>,
  /// The last tick a spared creature takes no harm until; `None` when not spared.
  pub(crate) spared_until: Option<u64>,
  /// Open wounds, in the order they opened.
  pub(crate) wounds: CreatureWounds,
}

impl GameInspectDamageModel {
  /// Suffix every immunity key ends with, left out of the lines.
  const IMMUNITY_SUFFIX: &'static str = "_immunity";

  /// Items a wrapped list puts on one line.
  const ITEMS_PER_LINE: usize = 4;

  /// Copies `model`, its armour's sections read from `objects`, and the creature's open `wounds`.
  pub(crate) fn of(model: &CreatureDamageModel<'_>, objects: &ObjectRegistry, wounds: Option<&CreatureWounds>) -> Self {
    Self {
      condition: model.config.condition.clone(),
      rank_factor: model.rank_factor,
      immunities: model.immunities.clone(),
      is_visual_immunities: model.is_visual_immunities,
      protections: model.protections.cloned(),
      skin: model.config.skin,
      armors: model
        .armors
        .iter()
        .map(|armor| GameInspectArmor::of(armor, objects))
        .collect(),
      spared_until: model.spared_until,
      wounds: wounds.cloned().unwrap_or_default(),
    }
  }

  /// Returns the health its open wounds take a game second (`BleedingSpeed` by `bleeding_v`).
  pub(crate) fn get_bleeding(&self) -> f32 {
    self.wounds.get_bleeding(self.condition.bleeding_factor) * self.condition.bleeding_rate
  }

  /// Returns the lines, one fact each and short: the hit share and last chance, the wounds bleeding now, how wounds
  /// bleed and heal, the rank factor, the immunities short of whole, the armour or hide, and the outfit and helmet
  /// worn. Every bone's armour is left to the reading.
  pub(crate) fn describe(&self) -> Vec<String> {
    let condition: &CreatureCondition = &self.condition;
    let mut first: String = format!("hit share {:.2}, ", condition.health_hit_part);

    if condition.killing_hit_threshold > 0.0 {
      first.push_str(&format!(
        "last chance above {:.2}: left at {:.2} for {} ms",
        condition.killing_hit_threshold,
        condition.last_chance_health,
        condition.invulnerable_time.as_millis()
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
        armor.section,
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

  /// Returns the bleeding line: what the open wounds take a game second and each wound's bone and size.
  fn describe_bleeding(&self) -> String {
    let wounds: &[CreatureWound] = self.wounds.get_wounds();

    if wounds.is_empty() {
      return String::from("no wounds");
    }

    let listed: Vec<String> = wounds
      .iter()
      .map(|wound| format!("{} {:.3}", wound.bone.as_deref().unwrap_or("no bone"), wound.get_size()))
      .collect();

    format!("bleeding {:.4}/game s: {}", self.get_bleeding(), listed.join(", "))
  }

  /// Returns the wound rate lines: what a wound's size bleeds and health regained, then how wounds heal.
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

  /// Returns the immunities lines: where they come from and each kind taken short of whole, a few to a line.
  fn describe_immunities(&self) -> Vec<String> {
    let source: &str = if self.is_visual_immunities { "visual" } else { "section" };
    let weakened: Vec<String> = self
      .immunities
      .get_factors()
      .into_iter()
      .filter(|(_, factor)| (factor - 1.0).abs() > f32::EPSILON)
      .map(|(key, factor)| format!("{} {factor:.2}", key.trim_end_matches(Self::IMMUNITY_SUFFIX)))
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

  /// Returns how many bones of `armors` stand at each armour but the `default` of every other, strongest first;
  /// `None` where no bone stops anything.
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

  /// Returns the line of what bone armour leaves a bullet: the `hit_fraction` a stopped one keeps, and the
  /// `piercing_scale` one past it is weighed by.
  fn describe_stopped(hit_fraction: f32, piercing_scale: f32) -> String {
    format!("  stopped bullet keeps {hit_fraction:.2}, AP scale {piercing_scale:.2}")
  }
}
