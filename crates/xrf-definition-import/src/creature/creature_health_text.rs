use std::fmt::Display;

use xrf_ltx::Section;

use crate::creature::bone_scale::BoneScale;
use crate::import::definition_text::DefinitionText;

/// The fields of one creature health as they are written, those at the game's default left out, so sections alike in
/// all of it give equal ones.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct CreatureHealthText {
  condition: Vec<(String, String)>,
  hit_scales: Vec<(String, String)>,
  skin: Vec<(String, String)>,
}

impl CreatureHealthText {
  /// Adds `field` of the condition.
  pub(crate) fn push_condition(&mut self, field: &str, value: f32) {
    Self::push(&mut self.condition, field, value);
  }

  /// Adds the zones of a `damage` section: bones that count alike together, those at its `default` line left out, a
  /// bone counting whole where there is no such line.
  pub(crate) fn push_bones(&mut self, bones: &Section) {
    let default: BoneScale = bones.get("default").map_or(BoneScale::WHOLE, BoneScale::parse);
    let mut zones: Vec<(BoneScale, Vec<&str>)> = Vec::new();

    for (field, scale) in [("default.hit", default.hit), ("default.wound", default.wound)] {
      if scale != 1.0 {
        Self::push(&mut self.hit_scales, field, scale);
      }
    }

    for (bone, line) in bones {
      let scale: BoneScale = BoneScale::parse(line);

      if bone.eq_ignore_ascii_case("default") || scale == default {
        continue;
      }

      match zones.iter_mut().find(|(zone, _)| *zone == scale) {
        Some((_, covered)) => covered.push(bone),
        None => zones.push((scale, vec![bone])),
      }
    }

    for (index, (BoneScale { hit, wound }, covered)) in zones.into_iter().enumerate() {
      let zone: String = format!("zones.{}", index + 1);

      Self::push(&mut self.hit_scales, &format!("{zone}.bones"), covered.join(", "));
      Self::push(&mut self.hit_scales, &format!("{zone}.hit"), hit);
      Self::push(&mut self.hit_scales, &format!("{zone}.wound"), wound);
    }
  }

  /// Adds a hide. Its hit fraction is always written, as a creature with nothing under its hide has none.
  pub(crate) fn push_skin(&mut self, armor: f32, hit_fraction: f32) {
    if armor != 0.0 {
      Self::push(&mut self.skin, "armor", armor);
    }

    Self::push(&mut self.skin, "hit_fraction", hit_fraction);
  }

  /// Writes it to `text` as the health `name`.
  pub(crate) fn write(&self, name: &str, text: &mut DefinitionText) {
    let header: String = format!("creature_health.{name}");

    let parts: Vec<(&str, &Vec<(String, String)>)> = [
      ("condition", &self.condition),
      ("hit_scales", &self.hit_scales),
      ("skin", &self.skin),
    ]
    .into_iter()
    .filter(|(_, fields)| !fields.is_empty())
    .collect();

    if parts.is_empty() {
      text.push_header(&header);
    }

    for (index, (part, fields)) in parts.into_iter().enumerate() {
      let path: String = format!("{header}.{part}");

      if index == 0 {
        text.push_header(&path);
      } else {
        text.push_part(&path);
      }

      for (field, value) in fields {
        text.push_field(field, value);
      }
    }
  }

  fn push(fields: &mut Vec<(String, String)>, field: &str, value: impl Display) {
    fields.push((String::from(field), value.to_string()));
  }
}
