use xrf_game_definition::DefinitionWriter;

use crate::body::body_zone_import::BodyZoneImport;
use crate::import::config_section::ConfigSection;

/// Import of a section of bones, each with a `factor, armor[, passes_bullet]` line (`SBoneProtections::reload`).
pub(crate) struct BoneArmorImport;

impl BoneArmorImport {
  /// Writes the piercing scale of `bones` and the armour of each into `armor`, one plate for each armour value, leaving
  /// out bones at the default. Armour below 0 counts as none.
  pub(crate) fn write(armor: &mut DefinitionWriter, bones: ConfigSection<'_>) {
    let default: f32 = bones.get("default").map_or(0.0, Self::parse_armor);
    let mut plates: Vec<(f32, Vec<&str>)> = Vec::new();

    armor.write("bullets.piercing_scale", bones.get_f32("ap_scale").unwrap_or(1.0));
    armor.write("bullets.default_armor", default);

    for bone in bones.list_keys() {
      // A line of another key is left unread, so it is noted.
      if bone.contains("hit_fraction") || matches!(bone, "ap_scale" | "default") {
        continue;
      }

      let value: f32 = bones.get(bone).map_or(0.0, Self::parse_armor);

      if value == default {
        continue;
      }

      match plates.iter_mut().find(|(plate, _)| *plate == value) {
        Some((_, covered)) => covered.push(bone),
        None => plates.push((value, vec![bone])),
      }
    }

    for (index, (value, covered)) in plates.into_iter().enumerate() {
      let plate: String = format!("bullets.plates.{}", index + 1);

      BodyZoneImport::write_group(armor, &plate, &covered);
      armor.write(&format!("{plate}.armor"), value);
    }
  }

  /// Parses a bone line's armour, its second number. A missing, unreadable or negative one is 0.
  fn parse_armor(line: &str) -> f32 {
    line
      .split(',')
      .nth(1)
      .and_then(|armor| armor.trim().parse::<f32>().ok())
      .unwrap_or_default()
      .max(0.0)
  }
}
