use xrf_game_health::{BoneProtections, CreatureCondition, CreatureDamageModel, HitImmunities, SkinArmor};

/// What weighs an inspected creature's hits, copied from health by the inspect read between two ticks: its condition,
/// a stalker's rank factor, the immunities in force, a stalker's bone armour or a monster's hide, and its last chance.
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
}

impl GameInspectDamageModel {
  /// Suffix every immunity key ends with, left out of the lines.
  const IMMUNITY_SUFFIX: &'static str = "_immunity";

  /// Items a wrapped list puts on one line.
  const ITEMS_PER_LINE: usize = 4;

  /// Copies `model`.
  pub(crate) fn of(model: &CreatureDamageModel<'_>) -> Self {
    Self {
      condition: model.config.condition.clone(),
      rank_factor: model.rank_factor,
      immunities: model.immunities.clone(),
      is_visual_immunities: model.is_visual_immunities,
      protections: model.protections.cloned(),
      skin: model.config.skin,
      spared_until: model.spared_until,
    }
  }

  /// Returns the lines: the health share, the last chance and any spare, the rank factor, the immunities short of
  /// whole, and the bone armour or hide.
  pub(crate) fn describe(&self) -> Vec<String> {
    let condition: &CreatureCondition = &self.condition;
    let mut lines: Vec<String> = vec![format!(
      "loses {:.2} of a hit's power as health",
      condition.health_hit_part
    )];

    lines.push(if condition.killing_hit_threshold > 0.0 {
      format!(
        "a killing hit above health {:.2} leaves it at {:.2}, unharmed for {} ms",
        condition.killing_hit_threshold,
        condition.last_chance_health,
        condition.invulnerable_time.as_millis()
      )
    } else {
      String::from("no last chance")
    });

    if let Some(tick) = self.spared_until {
      lines.push(format!("spared harm until tick {tick}"));
    }

    if let Some(factor) = self.rank_factor {
      lines.push(format!("its rank takes hits by {factor:.2}"));
    }

    lines.extend(self.describe_immunities());

    if let Some(protections) = &self.protections {
      lines.extend(Self::describe_protections(protections));
    }

    if let Some(skin) = self.skin {
      lines.push(format!(
        "hide armour {:.2}, a stopped bullet keeping {:.2}",
        skin.armor, skin.hit_fraction
      ));
    }

    lines
  }

  /// Returns the immunities lines: where they come from, then each kind taken short of whole.
  fn describe_immunities(&self) -> Vec<String> {
    let source: &str = if self.is_visual_immunities {
      "its visual"
    } else {
      "its section"
    };
    let weakened: Vec<String> = self
      .immunities
      .get_factors()
      .into_iter()
      .filter(|(_, factor)| (factor - 1.0).abs() > f32::EPSILON)
      .map(|(key, factor)| format!("{} {factor:.2}", key.trim_end_matches(Self::IMMUNITY_SUFFIX)))
      .collect();

    if weakened.is_empty() {
      return vec![format!("immunities from {source}: every kind taken whole")];
    }

    let mut lines: Vec<String> = vec![format!("immunities from {source}:")];

    lines.extend(Self::wrap(&weakened));

    lines
  }

  /// Returns the bone armour lines: the default and what a stopped bullet keeps, then the named bones by armour.
  fn describe_protections(protections: &BoneProtections) -> Vec<String> {
    let mut lines: Vec<String> = vec![format!(
      "bone armour {:.2} by default, a stopped bullet keeping {:.2}, AP scale {:.2}",
      protections.get_default_armor(),
      protections.hit_fraction,
      protections.ap_scale
    )];
    let mut groups: Vec<(f32, Vec<String>)> = Vec::new();

    for (bone, armor) in protections.get_armors() {
      match groups
        .iter_mut()
        .find(|(grouped, _)| grouped.to_bits() == armor.to_bits())
      {
        Some((_, bones)) => bones.push(String::from(bone)),
        None => groups.push((armor, vec![String::from(bone)])),
      }
    }

    groups.sort_unstable_by(|left, right| left.0.total_cmp(&right.0));

    for (armor, bones) in groups {
      let noun: &str = if bones.len() == 1 { "bone" } else { "bones" };

      lines.push(format!("bone armour {armor:.2} on {} {noun}:", bones.len()));
      lines.extend(Self::wrap(&bones));
    }

    lines
  }

  /// Returns `items` joined a few to an indented line, so a long list keeps the panel narrow.
  fn wrap(items: &[String]) -> impl Iterator<Item = String> + '_ {
    items
      .chunks(Self::ITEMS_PER_LINE)
      .map(|chunk| format!("  {}", chunk.join(", ")))
  }
}
