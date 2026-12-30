use xrf_game_definition::DefinitionWriter;
use xrf_game_weapons::{WeaponAttachmentDefinition, WeaponAttribute};
use xrf_weapon::WeaponAddonKind;

use crate::entity::imported_references::ImportedReferences;
use crate::import::config_section::ConfigSection;
use crate::import::definition_text::DefinitionText;
use crate::weapon::weapon_mount_import::WeaponMountImport;

/// Import of what the attachments of a tree do to the guns they fit.
pub(crate) struct WeaponAttachmentImport;

impl WeaponAttachmentImport {
  /// File for what attachments do, under a tree's `definitions`.
  const PATH: &'static str = "weapons/attachments.ltx";

  /// Attribute that each key of a silencer's section scales, with the greatest factor X-Ray takes
  /// (`CWeaponMagazined::LoadSilencerKoeffs`).
  const SILENCER_KEYS: [(WeaponAttribute, &'static str, f32); 6] = [
    (WeaponAttribute::HitPower, "bullet_hit_power_k", 1.0),
    (WeaponAttribute::Impulse, "bullet_hit_impulse_k", 1.0),
    (WeaponAttribute::BulletSpeed, "bullet_speed_k", 1.0),
    (WeaponAttribute::Dispersion, "fire_dispersion_base_k", 3.0),
    (WeaponAttribute::Recoil, "cam_dispersion_k", 1.0),
    (WeaponAttribute::RecoilIncrement, "cam_dispersion_inc_k", 1.0),
  ];

  /// Writes what each silencer of `mounts` does, and adds each to `references`.
  pub(crate) fn read_all(mounts: &WeaponMountImport, references: &mut ImportedReferences) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for name in mounts.list_items_of(WeaponAddonKind::Silencer) {
      let mut attachment: DefinitionWriter = DefinitionWriter::new::<WeaponAttachmentDefinition>();

      attachment.write("is_suppressing", true);
      references.add(name, "weapon_attachment", name);
      text.push(name, &attachment.finish());
    }

    text
  }

  /// Returns what the silencer of `section` multiplies, each attribute with its factor, without those it leaves as they
  /// are.
  pub(crate) fn read_factors(section: ConfigSection<'_>) -> Vec<(&'static str, f32)> {
    Self::SILENCER_KEYS
      .into_iter()
      .filter_map(|(attribute, key, most)| {
        let factor: f32 = section.get_f32(key)?.clamp(0.0, most);

        (factor != 1.0).then_some((attribute.get_name(), factor))
      })
      .collect()
  }
}
