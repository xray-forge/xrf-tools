use xrf_game_health::{
  BoneProtections, CreatureCondition, CreatureDamageModel, CreatureWound, CreatureWounds, HitImmunities, SkinArmor,
};

/// What weighs an inspected creature's hits, copied from health by the inspect read between two ticks: its condition,
/// a stalker's rank factor, the immunities in force, a stalker's bone armour or a monster's hide, its last chance, and
/// the wounds it bleeds by.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectDamageModel {
  pub condition: CreatureCondition,
  /// `None` for a creature rank does not weigh.
  pub rank_factor: Option<f32>,
  pub immunities: HitImmunities,
  /// Whether `immunities` are the visual's rather than the section's.
  pub is_visual_immunities: bool,
  /// A stalker's bone armour from its visual; `None` without one.
  pub protections: Option<BoneProtections>,
  /// A monster's hide; `None` for a creature without one.
  pub skin: Option<SkinArmor>,
  /// The last tick a spared creature takes no harm until; `None` when not spared.
  pub spared_until: Option<u64>,
  /// Open wounds, in the order they opened.
  pub wounds: CreatureWounds,
}

impl GameInspectDamageModel {
  /// Suffix every immunity key ends with, left out of the lines.
  const IMMUNITY_SUFFIX: &'static str = "_immunity";

  /// Items a wrapped list puts on one line.
  const ITEMS_PER_LINE: usize = 4;

  /// Copies `model` and the creature's open `wounds`.
  pub(crate) fn of(model: &CreatureDamageModel<'_>, wounds: Option<&CreatureWounds>) -> Self {
    Self {
      condition: model.config.condition.clone(),
      rank_factor: model.rank_factor,
      immunities: model.immunities.clone(),
      is_visual_immunities: model.is_visual_immunities,
      protections: model.protections.cloned(),
      skin: model.config.skin,
      spared_until: model.spared_until,
      wounds: wounds.cloned().unwrap_or_default(),
    }
  }

  /// Returns the health its open wounds take a game second (`BleedingSpeed` by `bleeding_v`).
  pub(crate) fn get_bleeding(&self) -> f32 {
    self.wounds.get_bleeding(self.condition.bleeding_factor) * self.condition.bleeding_rate
  }

  /// Returns the lines, one fact each and short: the hit share and last chance, the wounds bleeding now, how wounds
  /// bleed and heal, the rank factor, the immunities short of whole, and the armour or hide. Every bone's armour is left
  /// to the reading.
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
      lines.extend(Self::describe_protections(protections));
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

  /// Returns the bone armour lines: how many bones stand at each armour, strongest first, and what a stopped bullet
  /// keeps.
  fn describe_protections(protections: &BoneProtections) -> [String; 2] {
    let mut groups: Vec<(f32, usize)> = Vec::new();

    for (_, armor) in protections.get_armors() {
      match groups
        .iter_mut()
        .find(|(grouped, _)| grouped.to_bits() == armor.to_bits())
      {
        Some((_, count)) => *count += 1,
        None => groups.push((armor, 1)),
      }
    }

    groups.sort_unstable_by(|left, right| right.0.total_cmp(&left.0));

    let mut counted: Vec<String> = groups
      .into_iter()
      .map(|(armor, count)| format!("{armor:.2} on {count}"))
      .collect();

    counted.push(format!("{:.2} elsewhere", protections.get_default_armor()));

    [
      format!("armour (visual): {}", counted.join(", ")),
      format!(
        "  stopped bullet keeps {:.2}, AP scale {:.2}",
        protections.hit_fraction, protections.ap_scale
      ),
    ]
  }
}
